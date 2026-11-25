# 24 — Data & Persistence

## Ownership
| Data | Owner | Storage | Format |
|---|---|---|---|
| Traces & task summaries | Rust `TraceStore` | `files/traces/<task_id>.jsonl` + `<task_id>.meta.json` | JSONL (`schemas/trace-event.schema.json`) |
| Models | Rust `ModelManager` | `files/models/<id>/…`, `files/models/manifest.json` | binary + JSON |
| Macros | Kotlin writes, Rust validates/runs | `files/macros/<id>.json` | `schemas/macro.schema.json` |
| Settings | Kotlin `SettingsStore` | DataStore (Preferences) | key/value |
| Onboarding progress | Kotlin | DataStore | step enum + completed flag |
| Conversation history (optional) | Kotlin | Room `conversation.db` | messages table |
| Diagnostic log ring buffer | Rust | in-memory + `files/logs/diag.log` (rotating 1 MB × 3) | text |

`android:allowBackup="false"`; data extraction rules exclude all of `files/`.

## Trace format (`trace_version: 1`)
One JSON object per line:
```json
{"v":1,"task_id":"t_01HZ…","seq":12,"ts_ms":1732350000123,"kind":"tool_call","data":{"function":"tap_element","args":{"id":13},"confidence":0.82}}
```
Kinds: `task_started{command,source}` · `transcript{text,final}` · `route{kind:macro|fast|model,intent}` · `state{from,to}` · `screen_observed{package,node_count,screen_hash,interactive_count}` · `vision_result{texts,objects,latency_ms}` · `model_call{model,latency_ms,ok,summary}` · `tool_call{…}` · `policy_decision{result:allow|confirm|block,category?,reason}` · `confirmation{request_id,requested|approved|rejected|timeout}` · `action_result{result,latency_ms}` · `verification{method,passed}` · `mode_changed{mode,reason}` · `config_changed{keys}` · `warning{code}` · `task_finished{outcome,error_code?,duration_ms,actions}`.
Redaction applies at write time. Summaries only unless `debug_logging`.
`<task_id>.meta.json` = `TaskSummary` (id, command, started/finished ms, outcome, error_code, target_app, actions, duration_ms, source, mode, flags[needs_attention]) — enables list queries without parsing JSONL.
Retention: purge at engine start and daily by `trace_retention_days`; max 500 tasks or 50 MB (oldest first).

## DataStore keys (Preferences) → `EngineConfig`
`theme, language, start_on_boot, notif_show_steps, wake_enabled, wake_sensitivity, spoken_responses, earcon, tts_voice, vision_mode, judge_enabled, judge_threshold, backend_pref, lazy_load_models, max_steps, step_timeout_ms, task_timeout_ms, loop_detection, retry_max, confirm_<category>, denylist(json), trace_enabled, trace_retention_days, redact_text, debug_logging, conversation_enabled, onboarding_step, onboarding_done, quick_actions(json)`.
`SettingsStore.toEngineConfig()` is the **only** place config is assembled; unit-tested against defaults in `schemas/engine-config.schema.json`.

## Room (conversation)
`message(id PK, ts_ms, role{user|mika|system}, text, task_id?, state?)`. Cleared by S12/S31. Never stores screen contents.

## Model manifest
`schemas/model-manifest.schema.json`; example `schemas/model-manifest.example.json` (hashes are placeholders until Phase 0).

## Migration & versioning
`trace_version`, schema `$id` with version, DataStore migration on key renames, Room schema export + migrations tests.
