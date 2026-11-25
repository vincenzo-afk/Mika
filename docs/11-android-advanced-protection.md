# 11 — Advanced Protection (AAPM) & Operating Modes

> Claims about Android 17 behavior come from the source blueprint; verify with official docs in Phase 0. Design for the worst case.

## Expected behavior
With Advanced Protection on, AccessibilityService access may be limited to genuine accessibility tools; assistant/automation apps may be blocked or revoked. Deterministic, rule-based automation might remain allowed.

## Detection (`device/AdvancedProtection.kt`)
- Use `android.security.advancedprotection.AdvancedProtectionManager#isAdvancedProtectionEnabled()` where present (Android 16+; verify API level/permission). Return `null` (unknown) on older OS — never guess `false`.
- Runtime symptoms: service enabled but not connected; `rootInActiveWindow == null` persistently; system disables service → treat as `a11y_connected=false` + reason `SystemRestricted`.
- Re-evaluate on app resume, on service connect/disconnect, and on `ACTION_ADVANCED_PROTECTION_CHANGED` (if broadcast exists).

## Operating modes (engine computes; UI displays in S11, S23, S24)
| Mode | Condition | Capability |
|---|---|---|
| `Full` | a11y connected, models loaded, AAPM off/unknown | model loop + fast path + macros |
| `Deterministic` | a11y connected but AAPM on, or Needle unavailable | fast path + macros only |
| `VoiceOnly` | a11y not available | intents/deep links (`open_app`, settings panels, torch), TTS answers, no screen reading/tapping |
| Elevated (opt-in, dev) | user sets up Shizuku | input injection via Shizuku — off by default, scary-warning, not in v1 release unless ADR |

## UX rules
- S24 explains *why* a capability is unavailable in plain language and offers only legitimate recovery actions (open Settings, use Deterministic mode, read about AAPM). Never offer or attempt bypasses.
- Show a persistent banner on Home when mode ≠ Full; dismissible per mode change, never nagging.
- Trace mode changes (`mode_changed`).

## Distribution
Play Store restricts non-accessibility AccessibilityService use; plan sideload/F-Droid and show an explicit in-app disclosure (S04/S06).
