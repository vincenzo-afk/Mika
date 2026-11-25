# 26 — Diagnostics & Metrics

## Principle
Collect only what is measurable; `Option`/`null` = **Unavailable**. Never default to 0.

## Rust `MetricsSnapshot`
Per-stage latency histograms (p50/p95/count, last N=200): `stt_final, ui_capture, prune, vision, needle, judge, action, task_total, wake_to_first_action`; counters: tasks by outcome, policy blocks, confirmations, retries, loop detections; model stats per `ModelId`; `engine_uptime_ms`.
## Android collectors (Kotlin)
CPU: process CPU time delta / wall (`Process.getElapsedCpuTime`) sampled 1 Hz only while S33 is visible · RAM: `Debug.getPss()`/`ActivityManager.getProcessMemoryInfo` · battery: `BatteryManager` level & (if allowed) app consumption estimate via `BatteryStatsManager`/or marked Unavailable · thermal: `PowerManager.currentThermalStatus` · UI capture latency measured in `TreeSnapshotter` & reported to Rust via metrics callback or measured on the Rust side around `capture_ui`.
## DiagnosticsReport
`engine{status,mode,state,uptime,ffi_version,crate_versions}`, `models[{id,state,error}]`, `a11y{enabled,connected,restricted_reason}`, `mic{permission,in_use,last_test}`, `notifications`, `battery_exempt`, `aapm`, `tts{voices,offline_ready}`, `network{internet_permission:false}`, `last_error{code,time,message}`, `last_crash`, `storage{models_bytes,traces_bytes}`, `device{model,sdk,abi,ram_mb}` (no identifiers). Export redacts; JSON schema versioned.
## Crash handling
Rust panics caught at FFI; Kotlin `Thread.setDefaultUncaughtExceptionHandler` writes `last_crash.json` (stack + versions, no user content) then delegates. Shown in S32.
## Airplane-mode diagnostics
S32 guide + runtime check: `INTERNET` absent (release) and `ConnectivityManager` irrelevant; the claim shown is only “No network permission requested”, which is verifiable.
