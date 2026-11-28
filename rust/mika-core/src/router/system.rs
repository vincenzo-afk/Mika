//! Fast-path parsing of direct phone integrations: alarms, timers, media, volume, maps,
//! camera and device facts (`SystemCommand`). Input is already normalized (lowercase, wake
//! phrase stripped, spoken numbers expanded).

use mika_actions::{InfoKind, MediaOp, SystemCommand, VolumeOp};

/// Returns the system command `norm` asks for, if it is one.
pub fn match_system(norm: &str) -> Option<SystemCommand> {
    match_info(norm)
        .or_else(|| match_media(norm))
        .or_else(|| match_volume(norm))
        .or_else(|| match_camera(norm))
        .or_else(|| match_timer(norm))
        .or_else(|| match_alarm(norm))
        .or_else(|| match_navigate(norm))
        .or_else(|| match_play(norm))
}

fn match_info(norm: &str) -> Option<SystemCommand> {
    let what = match norm {
        "what time is it" | "what's the time" | "whats the time" | "what is the time"
        | "tell me the time" | "time" | "current time" => InfoKind::Time,
        "what's the date"
        | "whats the date"
        | "what is the date"
        | "what's today's date"
        | "what is today's date"
        | "what day is it"
        | "what day is today"
        | "today's date"
        | "date" => InfoKind::Date,
        "battery"
        | "battery level"
        | "what's my battery"
        | "whats my battery"
        | "how much battery"
        | "how much battery do i have"
        | "how much battery is left"
        | "battery percentage"
        | "what's the battery level"
        | "what is the battery level" => InfoKind::Battery,
        _ => return None,
    };
    Some(SystemCommand::Tell { what })
}

fn match_media(norm: &str) -> Option<SystemCommand> {
    let op = match norm {
        "pause" | "pause music" | "pause the music" | "pause song" | "pause the song"
        | "pause video" | "stop music" | "stop the music" => MediaOp::Pause,
        "play" | "resume" | "play music" | "resume music" | "continue playing" | "unpause" => {
            MediaOp::Play
        }
        "next" | "next song" | "next track" | "skip" | "skip song" | "skip this song"
        | "play next song" => MediaOp::Next,
        "previous" | "previous song" | "previous track" | "last song" | "go back a song" => {
            MediaOp::Previous
        }
        _ => return None,
    };
    Some(SystemCommand::Media { op })
}

fn match_volume(norm: &str) -> Option<SystemCommand> {
    let op = match norm {
        "volume up"
        | "turn up the volume"
        | "turn the volume up"
        | "increase volume"
        | "increase the volume"
        | "louder"
        | "make it louder" => VolumeOp::Up,
        "volume down"
        | "turn down the volume"
        | "turn the volume down"
        | "decrease volume"
        | "decrease the volume"
        | "lower the volume"
        | "quieter"
        | "make it quieter" => VolumeOp::Down,
        "mute" | "mute the phone" | "mute volume" | "silence" | "be quiet" => VolumeOp::Mute,
        "unmute" | "unmute the phone" => VolumeOp::Unmute,
        _ => return None,
    };
    Some(SystemCommand::Volume { op })
}

fn match_camera(norm: &str) -> Option<SystemCommand> {
    match norm {
        "take a selfie" | "selfie" | "open front camera" => {
            Some(SystemCommand::Camera { selfie: true })
        }
        "open camera" | "open the camera" | "camera" | "take a photo" | "take a picture"
        | "take photo" | "take picture" => Some(SystemCommand::Camera { selfie: false }),
        _ => None,
    }
}

/// "set a timer for 5 minutes", "5 minute timer", "timer for 90 seconds".
fn match_timer(norm: &str) -> Option<SystemCommand> {
    let rest = norm
        .strip_prefix("set a timer for ")
        .or_else(|| norm.strip_prefix("set timer for "))
        .or_else(|| norm.strip_prefix("start a timer for "))
        .or_else(|| norm.strip_prefix("timer for "))
        .map(str::to_string)
        .or_else(|| {
            let core = norm
                .strip_prefix("set a ")
                .or_else(|| norm.strip_prefix("start a "))
                .unwrap_or(norm);
            core.strip_suffix(" timer").map(str::to_string)
        })?;
    let seconds = parse_duration(&rest)?;
    (seconds > 0).then_some(SystemCommand::SetTimer { seconds })
}

/// Sums "<n> hour(s) <n> minute(s) <n> second(s)" and "an hour", "half an hour".
fn parse_duration(text: &str) -> Option<u32> {
    let text = text.replace("half an hour", "30 minutes").replace('-', " ");
    let words: Vec<&str> = text.split_whitespace().filter(|w| *w != "and").collect();
    let mut total = 0u32;
    let mut found = false;
    let mut i = 0;
    while i < words.len() {
        let n = match words[i] {
            "a" | "an" | "one" => Some(1),
            w => w.parse::<u32>().ok(),
        };
        if let (Some(n), Some(unit)) = (n, words.get(i + 1)) {
            let mult = match unit.trim_end_matches('s') {
                "hour" | "hr" => 3600,
                "minute" | "min" => 60,
                "second" | "sec" => 1,
                _ => 0,
            };
            if mult > 0 {
                total = total.saturating_add(n.saturating_mul(mult));
                found = true;
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    found.then_some(total)
}

/// "set an alarm for 7 am", "wake me up at 6:30", "alarm at 19:45".
fn match_alarm(norm: &str) -> Option<SystemCommand> {
    let rest = [
        "set an alarm for ",
        "set an alarm at ",
        "set alarm for ",
        "set alarm at ",
        "set a alarm for ",
        "wake me up at ",
        "wake me at ",
        "alarm for ",
        "alarm at ",
    ]
    .iter()
    .find_map(|p| norm.strip_prefix(p))?;
    let (hour, minute) = parse_clock(rest)?;
    Some(SystemCommand::SetAlarm {
        hour,
        minute,
        label: None,
    })
}

/// Parses "7", "7 am", "7:30 pm", "7.30 p.m.", "19:45", "7 30 am" into 24-hour time.
fn parse_clock(text: &str) -> Option<(u8, u8)> {
    let cleaned = text
        .replace("a.m.", "am")
        .replace("p.m.", "pm")
        .replace("a.m", "am");
    let cleaned = cleaned.replace("p.m", "pm").replace("o'clock", "");
    let mut parts = cleaned.split_whitespace().peekable();
    let first = parts.next()?;
    let (h, mut m) = match first.split_once([':', '.']) {
        Some((h, m)) => (h.parse::<u8>().ok()?, m.parse::<u8>().ok()?),
        None => (first.parse::<u8>().ok()?, 0),
    };
    if let Some(next) = parts.peek() {
        if let Ok(mm) = next.parse::<u8>() {
            m = mm;
            parts.next();
        }
    }
    let meridiem = parts.next();
    let hour = match meridiem {
        Some("am") if h == 12 => 0,
        Some("am") => h,
        Some("pm") if h < 12 => h + 12,
        Some("pm") => h,
        _ => h,
    };
    (hour < 24 && m < 60).then_some((hour, m))
}

/// "navigate to X", "directions to X", "take me to X".
fn match_navigate(norm: &str) -> Option<SystemCommand> {
    let place = [
        "navigate to ",
        "directions to ",
        "get directions to ",
        "take me to ",
        "show me the way to ",
        "how do i get to ",
    ]
    .iter()
    .find_map(|p| norm.strip_prefix(p))?
    .trim();
    (!place.is_empty()).then(|| SystemCommand::Navigate {
        place: place.to_string(),
    })
}

/// "play X" (but not "play" alone, which resumes media).
fn match_play(norm: &str) -> Option<SystemCommand> {
    let query = norm
        .strip_prefix("play some ")
        .or_else(|| norm.strip_prefix("play "))?
        .trim();
    (!query.is_empty()).then(|| SystemCommand::PlayMedia {
        query: query.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarms() {
        let alarm = |h, m| {
            Some(SystemCommand::SetAlarm {
                hour: h,
                minute: m,
                label: None,
            })
        };
        assert_eq!(match_system("set an alarm for 7 am"), alarm(7, 0));
        assert_eq!(match_system("wake me up at 6:30 pm"), alarm(18, 30));
        assert_eq!(match_system("set alarm for 7.30 a.m."), alarm(7, 30));
        assert_eq!(match_system("alarm at 19:45"), alarm(19, 45));
        assert_eq!(match_system("set an alarm for 12 am"), alarm(0, 0));
        assert_eq!(match_system("set an alarm for 7 30 pm"), alarm(19, 30));
        assert_eq!(match_system("set an alarm for 25"), None);
    }

    #[test]
    fn timers() {
        let t = |s| Some(SystemCommand::SetTimer { seconds: s });
        assert_eq!(match_system("set a timer for 5 minutes"), t(300));
        assert_eq!(
            match_system("set a timer for 1 hour and 30 minutes"),
            t(5400)
        );
        assert_eq!(match_system("timer for 90 seconds"), t(90));
        assert_eq!(match_system("set a 10 minute timer"), t(600));
        assert_eq!(match_system("set a timer for half an hour"), t(1800));
        assert_eq!(match_system("set a timer for later"), None);
    }

    #[test]
    fn media_volume_info_camera_maps() {
        assert_eq!(
            match_system("pause the music"),
            Some(SystemCommand::Media { op: MediaOp::Pause })
        );
        assert_eq!(
            match_system("next song"),
            Some(SystemCommand::Media { op: MediaOp::Next })
        );
        assert_eq!(
            match_system("turn up the volume"),
            Some(SystemCommand::Volume { op: VolumeOp::Up })
        );
        assert_eq!(
            match_system("what time is it"),
            Some(SystemCommand::Tell {
                what: InfoKind::Time
            })
        );
        assert_eq!(
            match_system("how much battery do i have"),
            Some(SystemCommand::Tell {
                what: InfoKind::Battery
            })
        );
        assert_eq!(
            match_system("take a selfie"),
            Some(SystemCommand::Camera { selfie: true })
        );
        assert_eq!(
            match_system("navigate to mumbai airport"),
            Some(SystemCommand::Navigate {
                place: "mumbai airport".into()
            })
        );
        assert_eq!(
            match_system("play despacito"),
            Some(SystemCommand::PlayMedia {
                query: "despacito".into()
            })
        );
        assert_eq!(
            match_system("play"),
            Some(SystemCommand::Media { op: MediaOp::Play })
        );
        assert_eq!(match_system("open youtube"), None);
    }
}
