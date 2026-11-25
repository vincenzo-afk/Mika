# 19 — Screens S01–S10: Onboarding & Setup

Conventions for all screen docs: **Route** · **Purpose** · **Layout** (top→bottom) · **Data** (state source) · **Actions** (→ call) · **States** (all must have preview + test) · **Accept** (testable). Strings in `strings.xml`; tokens from `17`.
Onboarding hides the bottom bar. Progress is persisted in `OnboardingStore` (`step` enum) so a killed app resumes (first-launch recovery).

## S01 Splash — `splash`
**Purpose** Start engine, decide where to go.
**Layout** Centered Mika logo + wordmark; thin animated waveform below (decorative, visibly idle — not a progress claim); small status line.
**Data** `EngineHost` init result; `OnboardingStore`; `ModelStatus` list (via engine).
**Actions (automatic)** init Rust engine → check models → check FFI version/compat → navigate: onboarding incomplete → resume step; else S11.
**States** `Initializing` (status line “Starting Mika…”) · `Ready` (navigate) · `Error` (card: error code title + message + **Retry** + **Open diagnostics**; e.g., FFI mismatch, native lib missing) · `ModelsMissing` (still navigates; Home shows banner).
**Accept** cold start to Home ≤ 2.5 s with models installed (measure); airplane mode fine; error card appears when native library absent; never stuck on splash > 10 s (timeout → error card).

## S02 Welcome — `onboarding/welcome`
**Purpose** Introduce Mika and offline promise.
**Layout** Logo; headline “Your private, on-device AI assistant.”; 3 short value rows (Voice-controlled · Works offline · You stay in control); primary **Get Started**.
**Data** none. **Actions** Get Started → S03 (`step=Privacy`).
**States** default only.
**Accept** one primary action; readable at font scale 1.5 without clipping.

## S03 Privacy introduction — `onboarding/privacy`
**Purpose** Explain local processing before any permission request.
**Layout** Title; list of six statements with icons: audio processed locally · screen information processed locally · no cloud AI requests · audio not persistently stored · logs stay on device · you control sensitive actions. Secondary link “How Mika uses Accessibility” (expands inline explanation). Primary **Continue**; text button **Back**.
**Actions** Continue → S04.
**Accept** statements match actual behavior (verified against `14`); expandable section present.

## S04 Permission center — `onboarding/permissions`
**Purpose** Hub for the four permissions (not a chain of raw Android dialogs).
**Layout** Title “Permissions”; intro line; four `PermissionCard`s in order: Microphone (wake word & speech), Accessibility (read screen & execute actions), Notifications (persistent service), Battery exemption (reliability). Each shows icon, why-text, **real** status chip, Enable/Fix button. Footer: **Continue** (always enabled) and a limits note computed from missing items (“Without Accessibility, Mika can only open apps and answer by voice.”).
**Data** `PermissionStatusRepository` (re-checked on every resume).
**Actions** card button → its step screen S05–S08. Continue → S09.
**States** each card ∈ `Granted | Needed | Denied | PermanentlyDenied | Unavailable(reason)`; Accessibility also `EnabledButNotConnected`, `SystemRestricted`.
**Accept** returning from Android Settings updates status without manual refresh; status never shows Granted unless verified; Continue works with limits note.

## S05 Microphone setup — `onboarding/mic`
**Purpose** Request `RECORD_AUDIO`, verify audio actually works.
**Layout** Explanation; **Allow microphone** button; after grant, live level meter (real RMS) with “Say something” and **Test microphone** result (“Heard you” / “No input detected — check mic”).
**Actions** request permission; on `PermanentlyDenied` show “Open app settings” (system intent) with instructions.
**States** NotGranted · Requesting · Granted(no test) · Testing · TestPassed · TestFailed · PermanentlyDenied.
**Accept** meter reflects real input; denial path leads to working recovery; returns to S04.

## S06 Accessibility setup — `onboarding/accessibility`
**Purpose** Enable AccessibilityService with a prominent disclosure.
**Layout** Disclosure card (what is read — screen text, element labels; what is done — taps/typing you request; stays on-device; never password contents), numbered steps with Android Settings path, **Open Accessibility Settings** button, live status chip, **I’ve enabled it** not needed (auto-detect on resume).
**Data** service enabled + connected flags; AAPM detection (`11`).
**States** NotEnabled · EnabledNotConnected (explain/retry) · Connected · SystemRestricted (AAPM or policy; explain, offer Deterministic/VoiceOnly) · Unsupported.
**Accept** explicit consent text shown before launching Settings; verified only when service is connected; AAPM message appears when detected.

## S07 Notification setup — `onboarding/notifications`
**Purpose** Allow persistent foreground notification (shows state + Stop).
**Layout** Explanation + sample of the notification (static illustration labeled “Example”); **Allow notifications** (Android 13+ runtime request; older: info only).
**States** Granted · Needed · PermanentlyDenied (open settings) · NotRequired(API<33).
**Accept** correct behavior across API 30–35; denial doesn’t block continuing but warns that Stop control is hidden.

## S08 Battery optimization — `onboarding/battery`
**Purpose** Improve background reliability.
**Layout** Explanation (what happens if Android kills Mika); **Allow background activity** → system exemption request; OEM-specific hint card (detects manufacturer, links to generic guidance text); **Skip for now**.
**States** Exempt · NotExempt · Unavailable.
**Accept** status verified via `PowerManager`; skipping allowed; guidance reachable later in S37.

## S09 Model setup — `onboarding/models`
**Purpose** Make required models available offline.
**Layout** Intro; four `ModelCard`s (Whistle: Wake word + STT · Needle 3: Tool calling · Mirage: Visual perception · Laya: Candidate ranking — optional): purpose, size (from manifest or “Unknown”), status, version, checksum badge, load status, actions (**Import from storage**, Remove/Reinstall); storage total; **Continue**.
**Data** `EngineRepository.models()`; `ModelStatusChanged` events.
**Actions** Import → SAF picker → copy → `importModel` → verify → load (progress states). Release default never downloads; `withDownloader` flavor adds **Download** (clearly labeled).
**States per model** Missing · Importing · Verifying · ChecksumMismatch(error) · Verified · Loading · Loaded · LoadFailed(code) · BackendUnavailable.
**Rules** Continue enabled always; warns which features are unavailable (no Whistle → typed commands only; no Needle → Deterministic mode). Never show sizes/versions that weren’t read from manifest/file.
**Accept** wrong-file import yields clear error; checksum mismatch blocks load; sizes/versions come from real data.

## S10 Setup completion — `onboarding/complete`
**Purpose** Verify readiness honestly.
**Layout** Title; checklist with real status for: Rust engine initialized · Required models loaded · Microphone operational · Accessibility service connected · Notifications enabled · Safety policy initialized. Each row ✔ / ⚠ (+ short fix link). Message **“Your Mika assistant is ready.”** only when all required are ✔; otherwise “Mika is ready with limitations” + list. Button **Start Using Mika** (also in limited mode).
**Data** `snapshot`, permission repo, `app_policy()`.
**Actions** Start → mark onboarding complete → S11.
**Accept** headline text cannot appear unless every required item passes; back disabled; fix links deep-link to relevant step/screen.
