# 27 — Error Catalog

Rust `ErrorCode` (stable ints, shared with Kotlin via UniFFI). UI shows `title` + `message` + one recovery action. Spoken failures use `speech`.

| Code | Title | User message | Recovery | Speech |
|---|---|---|---|---|
| `E1001 ModelMissing` | Model missing | A required model isn't installed. | S22 import | “A model is missing.” |
| `E1002 ModelChecksumMismatch` | Model file invalid | The file doesn't match the expected checksum. | Reimport correct file | — |
| `E1003 ModelLoadFailed` | Model failed to load | The model couldn't start on this device. | Verify; switch backend to CPU | “A model failed to load.” |
| `E1004 BackendUnavailable` | Backend unavailable | GPU acceleration isn't available. | Use CPU backend | — |
| `E1005 ModelInferFailed` | Model error | The model failed while working. | Try again; see S32 | “I hit a model error.” |
| `E1006 PlanParseError` | Couldn't understand the plan | The model returned an unusable response. | Rephrase command | “I couldn't work that out.” |
| `E2001 A11yNotConnected` | Accessibility off | Mika can't see or control the screen. | S24 fix | “Accessibility is off.” |
| `E2002 A11yRestricted` | Restricted by Android | Android is limiting Accessibility access. | S24 explanation; Deterministic mode | — |
| `E2003 NoWindow` | Screen unavailable | Mika couldn't read the screen. | Retry; S37 | “I can't read this screen.” |
| `E2004 SecureWindow` | Protected screen | This screen blocks screenshots. | Use tree only | “This screen is protected.” |
| `E2005 ElementNotFound` | Element not found | The target wasn't on screen. | Retry/rephrase | “I couldn't find that.” |
| `E2006 ActionFailed` | Action failed | Android didn't perform the action. | Retry | “That didn't work.” |
| `E3001 MicPermission` | Microphone needed | Allow microphone access. | S05 | “I need the microphone.” |
| `E3002 MicInUse` | Microphone busy | Another app is using the microphone. | Close other app | — |
| `E3003 SpeechNotRecognized` | Didn't catch that | I couldn't understand the audio. | Speak again | “I didn't catch that.” |
| `E3004 NoTtsVoice` | No offline voice | No offline speech voice is installed. | TTS settings | — |
| `E4001 PolicyBlocked` | Blocked for safety | This action isn't allowed. | — | “I can't do that.” |
| `E4002 Denylisted` | App restricted | This app is on the restricted list. | S25 | “That app is restricted.” |
| `E4003 UserRejected` | Cancelled | You rejected the action. | — | “Cancelled.” |
| `E4004 ConfirmTimeout` | Approval timed out | No answer was given. | Try again | “Cancelled.” |
| `E4005 Cancelled` | Stopped | Task stopped. | — | “Stopped.” |
| `E5001 StepLimit` | Too many steps | Reached the step limit. | S30 | “That's taking too many steps.” |
| `E5002 StepTimeout` | Step timed out | A step took too long. | Retry | “That timed out.” |
| `E5003 TaskTimeout` | Task timed out | The task took too long. | S30 | “That took too long.” |
| `E5004 LoopDetected` | Stuck in a loop | Mika repeated the same action. | Rephrase | “I got stuck.” |
| `E6001 ProcessDied` | Mika restarted | The app restarted during a task. | Retry | — |
| `E6002 FfiVersionMismatch` | Update needed | App and engine versions differ. | Reinstall | — |
| `E6003 NativeLibMissing` | Engine not found | Native library missing. | Reinstall | — |
| `E6004 Internal` | Internal error | Something unexpected happened. | Export report (S32) | “Something went wrong.” |
| `E7001 MacroInvalid` | Macro invalid | The macro has errors. | S35 | — |
| `E7002 ModeUnsupported` | Not available in this mode | Needs Full mode. | S24 | “That needs full mode.” |
Every code has a catalog entry in Rust (`error.rs`) and string resources in Kotlin; a unit test ensures both cover all codes.
