# 10 — Execution Loop, Fast Path, Macros & Safety

## 1. Loop (maps 1:1 to `EngineState`)
1. **WakeDetected/Listening/Transcribing** (Whistle) or typed text or mic button.
2. **Understanding**: normalize → route: `Macro` (name match) → `FastPath` (rules) → `Model`.
3. **Planning/Observing**: capture UI → prune. Capture screenshot + Mirage only if `vision_mode=Always`, OR (`Auto` AND (pruned interactive nodes < 3, OR goal references visual features, OR previous step `NotFound`)), never if `Never`.
4. **Planning (decide)**: Needle → `ToolCall`; Laya if enabled and ambiguous.
5. **Executing**: policy validate → (maybe `AwaitingConfirmation`) → `Actuator.perform`.
6. **Verifying**: re-observe; `screen_hash` changed or expectation met; retry once via fallback; else re-plan.
7. Terminal: `Completed | Failed | Cancelled`, speak result, hold 3 s, return to `Idle`.

## 2. Normalization
Lowercase, trim, strip fillers (“please”, “can you”, “hey mika”), collapse whitespace, expand spoken numbers, keep original transcript for traces.

## 3. Fast path (deterministic; no model; works in `Deterministic` and `VoiceOnly` where applicable)
| Pattern | Action |
|---|---|
| `open|launch|start <app>` | `open_app{name}` via `AppCatalog.resolve` (exact → prefix → fuzzy Levenshtein ≤ 2; ambiguous → ask_user) |
| `go back` / `back` | `back` |
| `go home` / `home` | `home` |
| `recent apps` / `recents` | `recents` |
| `open notifications` / `quick settings` | respective |
| `turn on|off wifi|bluetooth|flashlight|do not disturb|airplane mode` | `set_toggle` |
| `set brightness to N` | `set_toggle{brightness,level}` |
| `scroll up|down` | `scroll` |
| `take a screenshot` | `take_screenshot` |
| `read (the) screen` | `read_screen` |
| `stop|cancel|never mind` | `cancel` |
Rules live in `router/fast.rs` as a table with unit tests (≥ 5 phrasings each). Unknown → model route (Full mode) or spoken “I can’t do that in this mode” (Deterministic/VoiceOnly).

## 4. Dictation flow (typing text)
Needle chooses *where* to type; the *text* must come from the user. When a task needs text (“reply …”), Mika calls `ask_user("What should I say?")`, listens, transcribes, shows the exact text in the confirmation sheet, and then `type_text`. If the user’s command already contains the text (“send ‘on my way’ to Sam”), router extracts it as a literal slot. No invented replies (see AGENTS rule 12).

## 5. Macros
Defined in `25`. Router matches macro name/aliases first. Execution: each step is lowered and validated by the **same** policy; sensitive steps still pause; failure policy per macro (`stop|skip|continue`, default `stop`). `TaskView.planned_total` is known.

## 6. Latency budgets (measure; report in bench)
Wake < 150 ms · STT final < 500 ms · UI capture+prune < 120 ms · Mirage < 600 ms · Needle < 500 ms · Laya < 800 ms · Action < 150 ms. If GPU unavailable, record CPU numbers and adjust budgets by ADR.

## 7. Safety policy (must be implemented & tested before model loop is enabled)
**Kill switch:** notification Stop, in-app Stop (S14/S15/S12), voice “stop”, `cancel()` → no further actions, `Actuator` in-flight gesture cancelled, state `Cancelled` within 200 ms.
**Limits:** `max_steps`, `step_timeout_ms`, `task_timeout_ms`, loop detection.

**Confirmation categories** (`ConfirmCategory`) — detection on target node label/hint/content-desc, `type_text{submit}`, package category, and foreground package:
| Category | Keywords / signals (examples; localized lists in `policy/categories.rs`) | Default | Lock |
|---|---|---|---|
| `Send` | send, reply, post message, email send, submit | ON | warn-to-disable |
| `Payment` | pay, buy, purchase, checkout, place order, confirm payment, transfer | ON | **locked** |
| `Delete` | delete, remove, erase, clear data, factory reset | ON | warn-to-disable |
| `Uninstall` | uninstall, remove app | ON | **locked** |
| `Password` | change password, set password, reset PIN | ON | **locked** |
| `Permission` | allow, grant, enable accessibility/admin | ON | **locked** |
| `PublicPost` | post, publish, tweet, share publicly | ON | warn-to-disable |
| `FinancialApp` | any action inside banking/wallet package category | ON | **locked** |
“Locked” = cannot be disabled in v1 (ADR-0004). “warn-to-disable” = two-step dialog explaining risk; change is traced.
**Never allow the model to bypass policy:** classification runs after the model output and before execution; the policy cannot be influenced by screen text.
**Rejection:** user rejects or 30 s timeout → `Cancelled` (reason `UserRejected|ConfirmTimeout`), no auto-retry, spoken “Cancelled.”.
**Denylist (defaults):** banking/wallet package list (maintained in `policy/denylist_defaults.rs`: common banks/wallets/UPI/payments apps — include India-relevant ones such as Google Pay, PhonePe, Paytm, BHIM, plus major global ones), password managers, Mika (`ai.mika.assistant`), device admin/Play Protect settings screens. User-editable except Mika itself (locked) — S25 shows lock icon.
**Redaction:** password fields `[REDACTED]`; OTP-like 4–8 digit codes in notifications/messages redacted in traces when `redact_text`; screen text stored in traces only as summaries unless `debug_logging`.
**Secure windows (FLAG_SECURE):** screenshot fails → record `Secure`, use tree only.
**Logging:** every policy decision traced with reason code.

## 8. Spoken UX (when `spoken_responses`)
Short: “Opening Settings.”, “Done.”, “I need your approval to send this.”, failures: one sentence + reason (`27`). Earcon replaces speech for wake acknowledgment when `earcon`.

## 9. Verification
Where possible check expected foreground package or visible text; otherwise `screen_hash` change. Record `verification{method,passed}` in trace.

## 10. Result hold & UI hand-off
On terminal state the snapshot keeps `task.result` for 3 s (or until UI ack via `ack_result` — treat as optional in v1: UI simply navigates to S17) then `Idle`; the full record lives in TraceStore.
