# Decisions

## ADR-0001: Pin core Rust crate versions and toolchain targets
- **Date:** 2026-11-25  **Status:** accepted
- **Context:** `docs/02` and `docs/09` specify minimum versions (`Rust >= 1.80`, `UniFFI >= 0.28`), and Phase 0 verified `rustc 1.97.1`, `cactus-rs 0.3.0` (MSRV 1.85), and `uniffi 0.32.2` on crates.io.
- **Decision:** Pin `edition = "2021"`, `rust-version = "1.85"`, `uniffi = "0.32.2"`, `cactus-rs = "0.3.0"` (optional feature in `mika-models`), `serde = "1"`, `serde_json = "1"`, `schemars = "0.8"`, `thiserror = "2"`, `crossbeam-channel = "0.5"`.
- **Consequences:** All Rust crates compile cleanly on the host toolchain (`rustc 1.97.1`) and remain compatible with `cactus-rs`.
- **Alternatives considered:** Using `uniffi 0.28`; `0.32.2` is the current stable release on crates.io.

## ADR-0002: Proceed with PC-executable Phase 1–2 Rust core using trait + mock backends while T0.2–T0.4 await weights/device
- **Date:** 2026-11-25  **Status:** accepted
- **Context:** `T0.2`/`T0.3` require downloading model weights, and `T0.4` requires Android SDK/NDK and a physical arm64 phone (not present on this host). Per `AGENTS.md` §3 rule 3 and `docs/02` ("Phases 1–2 run on PC via `mika-cli` (Rust only) — no Android needed"), all Rust core crates (`mika-actions`, `mika-pruner`, `mika-models` traits + mock, `mika-core`, `mika-cli`) can be built and rigorously tested on PC without Cactus binaries or Android hardware.
- **Decision:** Build and test Phase 1 and Phase 2 Rust crates (`mika-actions`, `mika-models` traits + mock backend, `mika-pruner`, `mika-core`, `mika-cli`) behind `mika-models` traits, keeping `cactus` behind an optional Cargo feature until T0.2–T0.4 are completed on target hardware/with weights.
- **Consequences:** Zero fake data in release; clean separation of model traits from engine logic; full unit/integration test coverage on PC.
- **Alternatives considered:** Stalling all development until a physical Android phone and weights are attached. Rejected per `AGENTS.md` §2 ("Do not stall") and §5.

## ADR-0003: Default wake phrase and target device defaults
- **Date:** 2026-11-25  **Status:** accepted
- **Context:** `docs/16` lists open questions with recommended defaults (target arm64 >= 6 GB RAM, wake phrase "hey mika", sideload/F-Droid distribution, no on-device free-form text generator).
- **Decision:** Adopt all `docs/16` defaults: wake phrase `"hey mika"` (matching `schemas/engine-config.schema.json`), arm64 >= 6 GB RAM, offline-first sideload/F-Droid distribution, no free-form reply generation in v1.
- **Consequences:** Consistent with `schemas/engine-config.schema.json` and `AGENTS.md` §3 rules 5 and 12.
- **Alternatives considered:** Customizing wake phrase or adding an LLM; deferred to future ADRs if needed.


## ADR-0004: A denylisted foreground app only blocks actions that touch its content
- **Date:** 2026-11-28  **Status:** accepted
- **Context:** Mika's own package is on the locked denylist so the agent never operates its own UI. The policy also blocked every action while a denylisted app was in the foreground, so on a real phone (T0.4) no command issued from Mika's screen could ever start: "open settings" failed with `E4002`.
- **Decision:** With a denylisted app in front, block actions that read or touch its content (tap, type, scroll, swipe, back, long press, read_screen, drag) and allow actions that only leave it (open_app, home, recents, notifications, quick settings, web_search, wait, speak, ask_user, done, fail). An explicit denylisted *target* package is still always blocked.
- **Consequences:** The safety intent is unchanged (no interaction inside banking, wallet, password or Mika's own UI); commands can start from Mika. Covered by `blocks_denylisted_mika_and_upi_apps`.
- **Alternatives considered:** Removing Mika from the denylist. Rejected: it would let the agent press its own confirmation buttons.

## ADR-0005: Web search hands DuckDuckGo results to the user's browser
- **Date:** 2026-11-28  **Status:** accepted
- **Context:** The user requested search via DuckDuckGo. `AGENTS.md` §3.5 forbids the `INTERNET` permission and network SDKs in Mika.
- **Decision:** Add the `web_search { query }` action, lowered to an `ACTION_VIEW` intent for `https://duckduckgo.com/?q=...`. The browser performs the request; Mika gains no network permission and never reads results over the network.
- **Consequences:** Release APK stays without `INTERNET`. Mika cannot summarize results itself; it can read the results page through the AccessibilityService like any other screen.
- **Alternatives considered:** Calling the DuckDuckGo API from Mika. Rejected: requires `INTERNET`, violating §3.5.

## ADR-0006: Needle 3 plans one clause at a time; Rust grounds element text
- **Date:** 2026-11-28  **Status:** accepted
- **Context:** T0.3 probe on real weights: Needle 3 picks correct calls for short single commands with a small tool set ("open youtube", "turn on the flashlight", "tap Wi-Fi") but suppresses or misroutes them when given goal + full screen dump, misreads some literal commands ("go back" -> scroll, "type cats" -> scroll), and does not decompose multi-step goals.
- **Decision:** `CactusToolModel` sends Needle only the current clause, with 12 text-based tools; Rust maps element text to screen node ids with the judge; literal commands and anything Needle cannot ground fall back to the heuristic planner. Whistle (`CactusSpeechModel`) transcribes VAD-segmented utterances and handles the "hey Mika" wake phrase.
- **Consequences:** Models run only when needed: Whistle per spoken utterance, Needle per plan step. Open-ended multi-step understanding is limited by Needle's capability.
- **Alternatives considered:** Full screen-in-prompt planning (measured unreliable); llama.cpp fallback (larger, not yet needed).

## ADR-0007: Direct system integrations alongside screen control
- **Date:** 2026-11-28  **Status:** accepted
- **Context:** Doing everything by tapping screens is slow and fragile; built-in assistants use system APIs. The user asked for deeper phone integration.
- **Decision:** Add `Action::System(SystemCommand)` (alarm, timer, media keys, volume, play-from-search, navigation, camera, time/date/battery readout, toggles). Rust parses and decides (`router/system.rs`); Kotlin `SystemActions` executes through public intents and APIs (`AlarmClock`, `AudioManager`, `CameraManager.setTorchMode`, `MediaStore`, maps URIs). Wi-Fi, Bluetooth and airplane cannot be switched by apps since Android 10, so Mika opens the system panel rather than pretending. Telephony stays out of scope (AGENTS.md rule 11).
- **Consequences:** Common requests no longer depend on screen layout. `set_toggle` on/off now really toggles where Android allows it.

## ADR-0008: Hands-free voice: Whistle off the audio thread, half-duplex, island captions
- **Date:** 2026-11-28  **Status:** accepted
- **Context:** On device, transcribing on the microphone thread dropped audio, so "hey Mika" lost its first words; room noise produced phantom transcripts ("Thank you."); Mika heard its own TTS; Whistle auto-detected Spanish on noise; the mic peaks near 3% of full scale.
- **Decision:** Whistle runs on a worker thread fed by a channel; English is forced; clips are gain-normalized (capped 12x); captions are emitted only for speech addressed to Mika; the mic feeds silence while Mika speaks; spoken confirmations accept a clear yes/no only (both words = ignored). Accessibility for the sideloaded app needs Android's "restricted settings" approval, or Settings revokes the service whenever it opens.
- **Consequences:** Measured on Vivo I2407: spoken "hey Mika ..." commands reach the engine intact; captions show on the island overlay.
