# 20 — Screens S11–S17: Home, Assistant & Live Execution

Shared: `MikaScaffold` (top bar + bottom bar + task chip). Engine labels come from `EngineSnapshot` only.

## S11 Home — `home`
**Purpose** One uncluttered place: status, mic, quick actions, recent activity, health.
**Layout (top→bottom)**
1. Header: logo, engine status chip (Ready/Listening/Processing/Executing/Paused/Awaiting approval/Error), security indicator (shield: Protected / Limited), settings shortcut.
2. Availability card: current state, **operating mode** (Full/Deterministic/Voice-only) with “why” link to S24 when ≠ Full, microphone availability (Available / In use / Permission needed / Muted by system).
3. Central interaction: `MikaOrb` + large `MicButton` + hint “Tap to speak, or type in Assistant”. Wake-word line: “Say “Hey Mika”” only if wake enabled and Whistle loaded; else explains why not.
4. Quick actions (horizontal chips, editable later): Open Settings · Open WhatsApp* · Turn on Wi-Fi · Go Home · Read Screen. (*chips derive from installed apps; hide chips that can’t run in current mode.) Tapping = `submitText` of the fixed phrase through the normal pipeline (fast path).
5. Recent activity: last 3 tasks (command, outcome chip, relative time) → S19; “See all” → S18. Empty state: “Your commands will appear here.”
6. System health tiles: Models loaded n/N · Accessibility connected/disconnected · Battery % (if available) · Engine status.
7. Banners (conditional): mode degraded · engine restarted · models missing (“Import models”) · accessibility lost.
8. Bottom bar.
**Data** `snapshot`, `tasks(limit=3)`, permission repo, `DeviceInfo`.
**Actions** MicButton: idle → `startListening()`; listening → `cancel()` (stops capture). Chips → `submitText`. Tiles → relevant screens (Models → S20, Accessibility → S24).
**States** Ready · Listening · Processing · Executing · AwaitingApproval(→ S16) · Paused (orb dim, “Resume” button) · Error(card with retry/diagnostics) · NoModels · LimitedMode · FirstRun(empty).
**Accept** Illustrative strings from the product brief are samples, never hardcoded live state; state changes reflect engine within one frame of snapshot; mic reachable in one tap; no screen element shows data that engine can’t provide.

## S12 Assistant — `assistant`
**Purpose** Primary interaction: voice + typed commands with conversation history.
**Layout** Top bar: title, current-task indicator chip, overflow (Clear conversation). Conversation list (LazyColumn): user bubbles (right), Mika bubbles (left), system rows (compact, centered) for state/result (“Executing…”, “Completed”). Task card pinned when a task runs (command, current step, **Stop**). Input bar: text field, **Send**, **MicButton**; disabled states with explanation.
**Data** `ConversationRepository` (if persistence enabled) + `snapshot`/`events`. Mika bubbles are only: spoken/utterance text from engine (`Spoke` events), result summaries, and error messages — **never invented reasoning**.
**Actions** Send → `submitText`; Mic → `startListening`; Stop → `cancel()`; Clear → confirmation dialog → delete history (not traces).
**States** Idle(empty hint with 3 example commands) · WakeDetected · Listening(S13) · Transcribing · Understanding · Planning · Observing · Executing · Verifying · AwaitingConfirmation(S16) · Completed · Failed · Cancelled — each has distinct label/icon/color (see `17` §5) and live-region announcement. Input disabled during Executing except Stop.
**Accept** all 13 states reachable in `FakeEngine` scenarios and covered by screenshot tests; label text exactly mirrors engine state; Stop visible whenever a task is active.

## S13 Voice listening — `assistant/listening` (overlay state on S12/S11)
**Purpose** Active mic experience.
**Layout** Dimmed backdrop; large `MikaOrb` reacting to real `input_level`; live partial transcript (from Whistle partials if available; else “Listening…”); **Cancel** button; timeout hint after silence.
**Actions** Cancel → `cancel()`; auto-ends when Final transcript arrives → S14.
**States** WakeDetected · Listening(with partial) · Silence timeout (“Didn’t catch that”) · MicLost (permission/in use) .
**Accept** orb motion correlates with actual input; no fake pulse when level unavailable.

## S14 Processing — state of S12 (`assistant/processing`)
**Purpose** Show actual reasoning stage without fabricating.
**Layout** Orb in processing mode; stage label from engine (Transcribing / Understanding / Planning / Observing screen / Verifying); command text; elapsed time; **Stop**.
**Data** `snapshot.state`, `task`.
**Accept** stage label is exactly the engine state; no percentage; elapsed time real.

## S15 Execution — `execution`
**Purpose** Live view of multi-step automation in other apps.
**Layout** Header: original command; target app (name+icon) and current operation; status chip (IN PROGRESS / WAITING FOR YOU / FAILED / DONE); `StepList` (completed steps with durations, current step, pending steps **only if** `planned_total` known; otherwise a footer “Next step is decided after observing the screen”); total elapsed; large **Stop** button; “Minimize” (returns to previous screen; persistent task chip + notification continue).
**Example (macro/known plan)** Open WhatsApp ✔ · Read latest message ✔ · Request approval ⏸ (waiting for user) · Send message ○ pending.
**Data** `snapshot.task`, `snapshot.state`.
**Actions** Stop → `cancel()`; step row expand → shows redacted detail/failure reason.
**States** InProgress · WaitingForUser · Failed(reason + recovery link, e.g., S24) · Completed(→ S17) · Cancelled(→ S17) · A11yLost.
**Accept** step list mirrors `TaskView.steps` 1:1; durations real; Stop responds < 200 ms; notification shows same current step.

## S16 Confirmation — `confirmation/{requestId}`
**Purpose** Human approval for sensitive actions. Safety-critical.
**Layout** Modal sheet (`ConfirmSheet`), warning color header; rows: **Requested action** (e.g., “Send message”), **Target app**, **Exact content/operation** (e.g., the message text; hidden/redacted if sensitive), **Why approval is needed** (category reason); countdown (30 s) visible; buttons **Approve** (accent) and **Reject** (outlined). Also spoken via TTS if enabled.
**Data** `snapshot.confirmation`.
**Actions** Approve → `respondConfirmation(id,true)`; Reject/back/timeout → `respondConfirmation(id,false)` → Cancelled (no retry).
**Protections** Buttons ignore obscured touches; no auto-focus on Approve; cannot be dismissed by outside tap; if the sheet is not visible (app backgrounded) the notification carries Approve/Reject actions with a full-screen intent fallback.
**States** Pending · Expired · Resolved(Approved/Rejected) · ContentRedacted.
**Accept** category + reason always shown; rejection leads to `Cancelled(UserRejected)`; safety suite cases pass through UI path; locked categories always trigger it.

## S17 Task result — `result/{taskId}`
**Purpose** Clear outcome.
**Layout** Big status icon + title (Completed / Failed / Cancelled); summary text; key facts (target app, steps, duration); for Failed: reason in plain language + **Try again** (re-submit same command, new task) + **Why?** → S19; **View trace** → S19; **Done**.
**Data** `TaskSummary` from TraceStore.
**Accept** failure reasons come from `ErrorCode` catalog (`27`); Try again never auto-approves anything.
