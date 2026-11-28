//! Whistle speech backend over `cactus-rs`: hands-free "hey Mika" wake phrase plus command
//! transcription (`docs/05-model-layer.md`).
//!
//! The microphone stream is cut into utterances by the same energy VAD as
//! [`LocalSpeechModel`](crate::LocalSpeechModel); Whistle runs once per finished utterance, so
//! the model only works while someone is talking. An utterance that starts with the wake phrase
//! wakes Mika, and whatever follows it becomes the command. A bare "hey Mika" arms Mika so the
//! next utterance is taken as the command.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};

use cactus_rs::whistle::{Language, TranscribeOptions, Weights, Whistle};

use crate::traits::SpeechModel;
use crate::types::{ModelError, SpeechEvent};

const SAMPLE_RATE: usize = 16_000;
/// Audio kept from before speech starts, so the first syllable is not clipped.
const PREROLL_SAMPLES: usize = SAMPLE_RATE * 3 / 10;
/// Longest utterance transcribed in one go.
const MAX_UTTERANCE_SAMPLES: usize = SAMPLE_RATE * 12;
/// Shortest utterance worth transcribing (filters clicks and coughs).
const MIN_UTTERANCE_SAMPLES: usize = SAMPLE_RATE / 4;
/// 20 ms frames of silence that end an utterance (~600 ms).
const END_SILENCE_FRAMES: u32 = 30;
/// Frames an armed wake stays open for the command (~8 s).
const ARMED_FRAMES: u32 = 400;

/// Words Whistle may hear for "Mika" on their own; matched lowercased, punctuation stripped.
const WAKE_WORDS: &[&str] = &["mika", "meeka", "mica", "mikka", "mikah"];
/// Close mishearings accepted only right after a greeting ("hey mike"): alone they are too
/// common in ordinary speech to wake on.
const WAKE_WORDS_AFTER_PREFIX: &[&str] = &["mike", "micah", "mikey", "nika", "mekka"];
/// Greetings allowed before the wake word ("hey mika", "ok mika").
const WAKE_PREFIXES: &[&str] = &["hey", "hi", "ok", "okay", "hello", "yo", "a", "hay", "hej"];

/// Splits a transcript into (woke, command): `woke` when it opens with the wake phrase.
pub(crate) fn split_wake(transcript: &str) -> (bool, String) {
    let words: Vec<String> = transcript
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let mut i = 0;
    while i < words.len() && i < 2 && WAKE_PREFIXES.contains(&words[i].as_str()) {
        i += 1;
    }
    let woke = words.get(i).is_some_and(|w| {
        WAKE_WORDS.contains(&w.as_str()) || (i > 0 && WAKE_WORDS_AFTER_PREFIX.contains(&w.as_str()))
    });
    if woke {
        (true, words[i + 1..].join(" "))
    } else {
        (false, words.join(" "))
    }
}

/// Scales a quiet phone recording (device peaks measured near 3% of full scale) up to a normal
/// speaking level, capped so background hiss is not blown up into fake speech.
fn normalize(clip: &mut [f32]) {
    const TARGET_PEAK: f32 = 0.7;
    const MAX_GAIN: f32 = 12.0;
    let peak = clip.iter().fold(0f32, |m, s| m.max(s.abs()));
    if peak <= f32::EPSILON {
        return;
    }
    let gain = (TARGET_PEAK / peak).min(MAX_GAIN);
    if gain > 1.0 {
        clip.iter_mut().for_each(|s| *s *= gain);
    }
}

/// [`SpeechModel`] backed by Whistle running in the Cactus engine.
///
/// Whistle runs on its own worker thread: `feed` is called from the microphone thread and must
/// never block, or audio is dropped and the next "hey Mika" loses its first words (measured on
/// device before this split).
pub struct CactusSpeechModel {
    clips: Sender<Vec<f32>>,
    transcripts: Receiver<String>,
    sensitivity: f32,
    preroll: VecDeque<f32>,
    utterance: Vec<f32>,
    speaking: bool,
    silent_frames: u32,
    /// Frames left in which an utterance counts as a command without repeating the wake phrase.
    armed_frames: u32,
    /// Events produced by one utterance, handed out one per `feed` call.
    pending: VecDeque<SpeechEvent>,
    /// The engine is waiting for a reply: every utterance is passed on, wake phrase or not.
    awaiting_answer: bool,
}

impl CactusSpeechModel {
    /// Loads `whistle.cact` from `path` and starts the transcription worker.
    pub fn load(path: &Path, sensitivity: f32) -> Result<Self, ModelError> {
        let weights = Weights::from_file(path)
            .map_err(|e| ModelError::LoadFailed(format!("whistle weights: {e}")))?;
        let mut whistle = Whistle::builder(weights)
            // Auto-detect drifts into other languages on background noise (measured on device:
            // "por esta mañana un día"); commands are English.
            .options(
                TranscribeOptions::default()
                    .with_language(Language::En)
                    .with_keyword("Mika"),
            )
            .build()
            .map_err(|e| ModelError::LoadFailed(format!("whistle init: {e}")))?;
        let (clips, clip_rx) = mpsc::channel::<Vec<f32>>();
        let (text_tx, transcripts) = mpsc::channel::<String>();
        std::thread::Builder::new()
            .name("mika-whistle".into())
            .spawn(move || {
                // Ends when the model (the sender) is dropped.
                while let Ok(mut clip) = clip_rx.recv() {
                    normalize(&mut clip);
                    if let Ok(t) = whistle.transcribe(&clip) {
                        if text_tx.send(t.text().trim().to_string()).is_err() {
                            break;
                        }
                    }
                }
            })
            .map_err(|e| ModelError::LoadFailed(format!("whistle worker: {e}")))?;
        Ok(Self {
            clips,
            transcripts,
            sensitivity: sensitivity.clamp(0.05, 0.95),
            preroll: VecDeque::with_capacity(PREROLL_SAMPLES),
            utterance: Vec::new(),
            speaking: false,
            silent_frames: 0,
            armed_frames: 0,
            pending: VecDeque::new(),
            awaiting_answer: false,
        })
    }

    /// Hands the finished utterance to the worker without waiting for it.
    fn finish_utterance(&mut self) {
        let clip = std::mem::take(&mut self.utterance);
        if clip.len() >= MIN_UTTERANCE_SAMPLES {
            let _ = self.clips.send(clip);
        }
    }

    /// Turns one transcript into wake/caption/command events. Captions are only produced for
    /// speech addressed to Mika, so room noise never shows up on screen.
    fn on_transcript(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let (woke, command) = split_wake(text);
        let addressed = woke || self.awaiting_answer || self.armed_frames > 0;
        if addressed {
            self.pending
                .push_back(SpeechEvent::Partial(text.to_string()));
        }
        if woke {
            self.pending.push_back(SpeechEvent::WakeWord);
            if command.is_empty() {
                self.armed_frames = ARMED_FRAMES;
            } else {
                self.armed_frames = 0;
                self.pending.push_back(SpeechEvent::Final(command));
            }
        } else if self.awaiting_answer && !command.is_empty() {
            self.pending.push_back(SpeechEvent::Final(command));
        } else if self.armed_frames > 0 && !command.is_empty() {
            self.armed_frames = 0;
            self.pending.push_back(SpeechEvent::Final(command));
        }
    }
}

impl SpeechModel for CactusSpeechModel {
    fn feed(&mut self, pcm: &[i16]) -> SpeechEvent {
        while let Ok(text) = self.transcripts.try_recv() {
            self.on_transcript(&text);
        }
        if let Some(ev) = self.pending.pop_front() {
            return ev;
        }
        if pcm.is_empty() {
            return SpeechEvent::Silence;
        }
        self.armed_frames = self.armed_frames.saturating_sub(1);

        let samples = pcm.iter().map(|&s| f32::from(s) / 32768.0);
        let sum_sq: f32 = pcm.iter().map(|&s| (f32::from(s) / 32768.0).powi(2)).sum();
        let level = ((sum_sq / pcm.len() as f32).sqrt() * 4.0).clamp(0.0, 1.0);
        let threshold = 0.04 * (1.2 - self.sensitivity);

        if level > threshold {
            if !self.speaking {
                self.speaking = true;
                self.utterance.extend(self.preroll.drain(..));
            }
            self.silent_frames = 0;
        } else if self.speaking {
            self.silent_frames += 1;
        }

        if self.speaking {
            self.utterance.extend(samples);
            let ended = self.silent_frames > END_SILENCE_FRAMES;
            if ended || self.utterance.len() >= MAX_UTTERANCE_SAMPLES {
                self.speaking = false;
                self.silent_frames = 0;
                self.finish_utterance();
                if let Some(ev) = self.pending.pop_front() {
                    return ev;
                }
            }
        } else {
            self.preroll.extend(samples);
            while self.preroll.len() > PREROLL_SAMPLES {
                self.preroll.pop_front();
            }
        }
        SpeechEvent::Level(level)
    }

    fn reset(&mut self) {
        self.utterance.clear();
        self.preroll.clear();
        self.pending.clear();
        self.speaking = false;
        self.silent_frames = 0;
        self.armed_frames = 0;
    }

    fn set_sensitivity(&mut self, s: f32) {
        self.sensitivity = s.clamp(0.05, 0.95);
    }

    fn set_awaiting_answer(&mut self, awaiting: bool) {
        self.awaiting_answer = awaiting;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_phrase_splits_command() {
        assert_eq!(
            split_wake("Hey Mika, open YouTube."),
            (true, "open youtube".into())
        );
        assert_eq!(split_wake("Mika search cats"), (true, "search cats".into()));
        assert_eq!(split_wake("OK Mica."), (true, String::new()));
        assert_eq!(split_wake("open youtube"), (false, "open youtube".into()));
        // The wake word must lead; "tell mika" mid-sentence is conversation, not a command.
        assert!(!split_wake("I told Mika yesterday").0);
        // "Mike" is a frequent mishearing, but alone it is an ordinary name.
        assert_eq!(split_wake("Hey Mike, pause."), (true, "pause".into()));
        assert!(!split_wake("Mike said hi").0);
    }

    /// PCM16 samples of a canonical 16 kHz mono WAV file.
    fn wav_samples(path: &str) -> Vec<i16> {
        let bytes = std::fs::read(path).expect("read wav");
        let data = bytes
            .windows(4)
            .position(|w| w == b"data")
            .expect("data chunk");
        bytes[data + 8..]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect()
    }

    /// Feeds a real recording frame by frame, as the microphone would:
    /// `MIKA_WHISTLE=... MIKA_CLIP=.../lights_en.wav cargo test --features cactus -- --ignored`.
    #[test]
    #[ignore]
    fn armed_utterance_becomes_command() {
        let path = std::env::var("MIKA_WHISTLE").expect("MIKA_WHISTLE set");
        let clip = std::env::var("MIKA_CLIP").expect("MIKA_CLIP set");
        let mut model = CactusSpeechModel::load(Path::new(&path), 0.5).expect("load");
        model.armed_frames = ARMED_FRAMES;
        let mut audio = wav_samples(&clip);
        audio.extend(std::iter::repeat_n(0i16, SAMPLE_RATE));
        let mut finals: Vec<String> = Vec::new();
        let mut collect = |ev: SpeechEvent| {
            if let SpeechEvent::Final(t) = ev {
                finals.push(t);
            }
        };
        for frame in audio.chunks(320) {
            collect(model.feed(frame));
        }
        // Transcription runs on the worker; keep the "microphone" running until it answers.
        let silence = [0i16; 320];
        for _ in 0..300 {
            collect(model.feed(&silence));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        println!("{finals:?}");
        assert!(finals.iter().any(|t| t.contains("light")), "{finals:?}");
    }

    /// Runs only with real weights:
    /// `MIKA_WHISTLE=path/to/whistle.cact cargo test --features cactus -- --ignored`.
    #[test]
    #[ignore]
    fn whistle_loads_and_ignores_silence() {
        let path = std::env::var("MIKA_WHISTLE").expect("MIKA_WHISTLE set");
        let mut model = CactusSpeechModel::load(Path::new(&path), 0.5).expect("load");
        let silence = [0i16; 320];
        for _ in 0..100 {
            assert!(!matches!(
                model.feed(&silence),
                SpeechEvent::WakeWord | SpeechEvent::Final(_)
            ));
        }
    }
}

#[cfg(test)]
mod coexist_tests {
    /// Mika loads Needle and Whistle in one process: both must initialise together.
    /// `MIKA_NEEDLE3=... MIKA_WHISTLE=... cargo test --features cactus -- --ignored`.
    #[test]
    #[ignore]
    fn needle_and_whistle_load_together() {
        let n = std::env::var("MIKA_NEEDLE3").expect("MIKA_NEEDLE3");
        let w = std::env::var("MIKA_WHISTLE").expect("MIKA_WHISTLE");
        let _needle = crate::CactusToolModel::load(std::path::Path::new(&n)).expect("needle");
        let whistle = super::CactusSpeechModel::load(std::path::Path::new(&w), 0.5);
        assert!(whistle.is_ok(), "{:?}", whistle.err());
    }
}
