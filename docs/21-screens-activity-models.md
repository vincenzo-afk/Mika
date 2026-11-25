# 21 — Screens S18–S22: Activity & Models

## S18 Activity — `activity`
**Purpose** History of all commands/results from real traces.
**Layout** Top bar “Activity”, search (command text), filter chips: All · Completed · Failed · Cancelled · Needs attention (failed + sensitive-rejected + policy-blocked). List of `ActivityRow` grouped by day: command, timestamp, target app (icon+name), outcome chip, number of actions, duration. Overflow: Purge old traces, Clear all (confirm).
**Data** `tasks(TaskQuery{filter,search,offset,limit})` paged (Paging or manual 30/page).
**Actions** row → S19. Pull-to-refresh not needed (live via `TaskFinished` event).
**States** Loading · Empty(“No activity yet”; if tracing disabled: explain + link S31) · Populated · Error · TracingDisabled.
**Accept** list matches trace files on disk; filters correct; new task appears within 1 s of finish; deleting a trace removes the row.

## S19 Activity details — `activity/{taskId}`
**Purpose** Inspect an execution trace.
**Layout** Header summary (command, outcome, duration, mode, app). Sections (collapsible, timeline order): Original transcript · Normalized intent/route (Macro/Fast/Model) · State transitions (with timestamps) · Screen observations (package, node count, hash; **no sensitive contents**) · Model decisions (model, latency, summarized output) · Tool calls (function + redacted args) · Policy decisions (allowed/blocked/confirm + reason) · Action results · Verification results · Failure reason (+ error code). Footer actions: **Copy diagnostic info**, **Export JSONL** (share sheet), **Delete trace** (confirm).
**Data** `trace(taskId)` (paged if large).
**Rules** Passwords/OTP/redacted values appear as `[REDACTED]`; when `debug_logging` was off, text bodies are summaries only.
**States** Loading · Loaded · NotFound(deleted/purged) · Corrupt(partial; show what parsed).
**Accept** every event kind in `schemas/trace-event.schema.json` has a renderer; export file validates against schema; delete is permanent and confirmed.

## S20 Models — `models`
**Purpose** Overview of installed/missing/optional models and backend.
**Layout** Summary card: models loaded n/N, total storage used, backend availability (Cactus GPU/CPU, ORT). Sections: Installed · Missing · Optional. `ModelCard` list (name, purpose, version, size, load status, checksum badge). FAB/button **Add model** → S22.
**Data** `models()`, `ModelStatusChanged`.
**States** Loading · Populated · NoneInstalled · BackendUnavailable(banner) · Error.
**Accept** values come from engine; storage = sum of real file sizes; status updates live during load.

## S21 Model details — `models/{modelId}`
**Layout** Header (name, purpose, required/optional badge). Rows: architecture/backend · version · file size · SHA-256 (expected + actual, truncated with copy) and **verification status** · last loaded (time) · memory usage (**“Unavailable”** if not measurable) · performance stats (calls, p50/p95 latency from `ModelStats`; “No data yet” if none). Actions: **Verify now**, **Load/Unload**, **Reinstall**, **Remove** (confirm; warns which features break).
**States** per `ModelState`; Error shows `ErrorCode` + fix text.
**Accept** Verify recomputes hash off main thread with progress; Remove really deletes files; stats are measured, not placeholders.

## S22 Model installation — `models/{modelId}/install`
**Purpose** Import/validate/install/load with clear steps.
**Layout** Stepper: 1 Select file (SAF) · 2 Validate format · 3 Verify SHA-256 vs manifest · 4 Verify manifest entry · 5 Install · 6 Load. Each step shows pending/running/ok/error with message. Final: success card or error card with recovery (“Wrong model for slot”, “Checksum mismatch — file is corrupted or not the expected version”, “Backend unavailable”). Cancel available until Install step.
**Data** `importModel`, `verifyModel`, `loadModel` + status events.
**Rules** No silent network. Unknown-hash models are blocked in release (S22 explains and links to manifest requirements).
**States** Idle · Running(step) · Failed(step,code) · Succeeded.
**Accept** every failure maps to an `ErrorCode`; partial files cleaned up; reopening after kill shows no stale “installing”.
