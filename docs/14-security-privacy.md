# 14 — Security & Privacy

## Principles
Offline by construction · least privilege · user in control · transparent logs · no fabricated claims.

## Threat model
| Threat | Mitigation |
|---|---|
| Prompt injection via on-screen text | screen text delimited as untrusted data; policy runs after model; confirmations for sensitive classes |
| Runaway automation | step/time limits, loop detection, kill switch, confirmation timeout |
| Data exfiltration | no `INTERNET` in release; no analytics; local logs only; `allowBackup=false`; exclude traces from auto-backup |
| Sensitive data in logs | redaction in Rust before storage; password fields never read; `debug_logging` off by default and clearly flagged |
| Other apps abusing Mika | no exported action-triggering components; engine API reachable only in-process |
| Model tampering | SHA-256 manifest verification; atomic installs; unknown hash blocked in release |
| Accidental activation | wake sensitivity, earcon, persistent notification + on-screen listening indicator, Pause |
| Malicious macro | macros validated; same policy; sensitive steps always confirm; macros cannot disable policy |
| Tapjacking of confirmation | confirmation UI uses `FLAG_SECURE`-style protections where feasible and requires explicit button taps; filter obscured touches (`filterTouchesWhenObscured`) on Approve/Reject |
| Trace export leakage | export shows redaction notice; share sheet is user-initiated |

## Privacy data map
| Data | Stored? | Where / retention |
|---|---|---|
| Audio | no (memory only) | — |
| Screenshots | no (memory only; debug option clearly flagged) | — |
| Accessibility tree | summarized in traces (counts/hash/labels redacted) | per `trace_retention_days` |
| Transcripts/commands | yes in traces/conversation | user-controlled retention, deletable |
| Settings | yes (DataStore) | until cleared |
| Models | yes | until removed |

## Permissions rationale (shown in S04–S08, S24)
Microphone: wake word + speech. Accessibility: read screen + perform actions you request. Notifications: persistent service indicator with Stop. Battery: reliability in background.

## Data deletion (S31)
Clear traces · clear conversation · clear macros · clear all app data (confirm) — each reports what was deleted.

## Disclosure
Prominent AccessibilityService disclosure (S06) stating what is read, that it stays on-device, and that it is used to operate apps at the user’s request.
