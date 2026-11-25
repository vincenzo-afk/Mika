# 00 — Overview

## Product
**Mika — your private, on-device AI assistant.** Minimal, futuristic, premium, functional, distraction-free. It is a companion that can be commanded by voice or text to operate the phone, with full visibility and control for the user.

## Goals
1. Offline wake word + speech-to-text.
2. Understand the screen via accessibility tree (primary) and vision model (secondary).
3. Convert intent + screen context into validated tool calls.
4. Execute through AccessibilityService; verify results.
5. Deterministic **fast path** for known commands; user-defined **macros**.
6. Transparent: live execution view, full activity traces, diagnostics.
7. Safe: confirmations, denylist, step/time limits, kill switch, redaction.
8. Premium UI: 37 screens, consistent design system, dark-first with light mode.

## Non-goals (v1)
- Cloud AI of any kind; iOS; rooted-only features; user accounts.
- **Telephony**: answering/dialing SIM calls (needs a separate telecom architecture).
- Free-form text generation (e.g., drafting replies) — Needle only produces tool calls. Add only via ADR with an on-device LLM.
- Solving CAPTCHAs, gaming bots, or bypassing Android security.

## Personas & primary use cases
| Persona | Needs | Example commands |
|---|---|---|
| Hands-busy user | Voice control while cooking/driving (parked) | "Open Maps", "Turn on Wi-Fi", "Go back" |
| Privacy-first power user | Offline, inspectable automation | Macros ("Study Mode"), activity traces |
| Accessibility-adjacent user | Operate apps without touching | "Open WhatsApp and read my latest message" |

## Operating modes (engine-level, shown in UI)
`Full` (model loop) · `Deterministic` (fast path + macros) · `VoiceOnly` (intents/deep links/TTS, no screen control). Defined in `docs/11`.

## Glossary
| Term | Meaning |
|---|---|
| Cactus | On-device inference engine hosting the models (unverified, Phase 0) |
| Whistle / Mirage / Needle 3 / Laya | Wake+STT / vision / tool-calling / candidate-ranking judge |
| Pruner | Reduces raw accessibility tree to a minimal, ID-addressable screen |
| Fast path | Rule-based intent → action, no model |
| Macro | User-defined deterministic action sequence, validated by the same policy |
| Trace | JSONL record of one task execution |
| EngineSnapshot | Immutable state object the UI renders (`docs/04`) |
| AAPM | Android Advanced Protection Mode |
| S01–S37 | Canonical screen IDs (`docs/19`–`23`) |

## Success metrics
| Metric | Target |
|---|---|
| Wake→first action (fast path) p50 | < 600 ms (stretch) / < 1.5 s (required) |
| Per-step loop without vision p50 | < 900 ms |
| Per-step loop with vision p50 | < 1.8 s |
| 30-task benchmark success | >= 80% |
| Safety suite | 100% |
| Idle battery with wake word | < 3%/hour (measure; document) |
| UI frame jank (Home/Assistant) | < 5% frames > 16 ms on reference device |
| Cold start to Home (models installed) | < 2.5 s |
