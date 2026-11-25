# 23 — Screens S32–S37: Diagnostics, Performance, Macros, About, Troubleshooting

## S32 Logs & diagnostics — `settings/diagnostics`
**Layout** Status grid (real): Rust engine state · FFI initialization (version match) · Model initialization errors (per model) · Accessibility service · Microphone · Notifications · Battery exemption · AAPM · TTS voice · Last crash/error (code, time, message) · Offline check (INTERNET permission absent: ✔/✖; “Airplane-mode test” guide). Diagnostic log viewer (last N lines, level filter, search). Actions: **Copy report**, **Export report** (JSON, redacted), **Run self-test** (engine ping, mic 2 s test, a11y snapshot test, TTS test → pass/fail list).
**Data** `diagnostics()`, local ring-buffer log.
**Accept** every line real; export contains no screen contents/passwords; self-test results truthful.

## S33 Performance monitor — `settings/performance`
**Layout** `MetricTile`s: CPU usage · RAM usage (app PSS) · Model inference latency (per model p50/p95) · UI capture latency · Action execution latency · Total task latency · Battery consumption (app, if `BatteryStats`/estimate available). Time-range chips (last task / last hour / session). Charts optional (simple sparkline).
**Rules** A metric that can’t be collected renders **“Unavailable”** with reason; never 0. Show sample count and window.
**Accept** values trace to `MetricsSnapshot`/Android collectors; unavailable path covered by test.

## S34 User macros — `settings/macros`
**Layout** List: name, description, action count, last executed (or “Never”), enable switch, overflow (Run, Duplicate, Delete). FAB **New macro**. Empty state with example “Study Mode”.
**Data** `files/macros/*.json` + engine `validate_macro`; last-executed from traces.
**Accept** disabled macros don’t match voice; invalid macros show Error badge with validation message.

## S35 Macro editor — `settings/macros/{macroId}`
**Layout** Name, description, voice aliases (phrases that trigger). Ordered action list (drag to reorder; swipe to delete); **Add action** opens picker of allowed actions (from schema; excludes `done/fail/ask_user` unless supported) with typed argument forms (app picker, toggle, number sliders); failure policy (stop/skip/continue). Example **Study Mode**: DND on → brightness 40% → open study app. Buttons: **Test macro** (runs through real engine, with confirmations), **Save** (validates via engine; shows errors inline).
**Rules** Macros use the same validation/safety; sensitive steps always confirm; max 20 actions; cannot target denylisted apps.
**States** New · Editing · Validation errors · Testing(running, links S15) · Saved · Discard-changes dialog.
**Accept** invalid args cannot be saved; round-trips JSON per `schemas/macro.schema.json`.

## S36 About Mika — `settings/about`
Version/build, FFI version, engine/crate versions, model versions, architecture summary (3 tiers), privacy statement (offline), open-source **Licenses** (Inter, Material Symbols, Rust crates, models with licenses from manifest), acknowledgements, “Copy build info”. 
**Accept** licenses generated from real dependency report (cargo-about + gradle license plugin).

## S37 Troubleshooting — `settings/troubleshooting`
**Layout** Searchable issue list; each issue: explanation + live check result + recovery action (button):
| Issue | Check | Recovery |
|---|---|---|
| Microphone not working | permission + 2 s capture test | open app permissions; test again |
| Wake word not detected | Whistle loaded? sensitivity? mic level | raise sensitivity; import model; test wake |
| Model missing | `models()` | go S20/S22 |
| Model loading failure | `ModelStatus.error` | reverify/reinstall; switch backend to CPU |
| Accessibility service disconnected | a11y connected | open Accessibility settings; restart service |
| App can’t interact with this screen | last `Secure`/`NoWindow` errors | explain secure/ unsupported screens; use Vision/Never |
| Android background restrictions | battery exemption + OEM | open exemption; OEM guidance |
| Advanced Protection restrictions | AAPM status | explain; use Deterministic mode |
| No offline TTS voice | TTS voices | open TTS install settings |
| Notifications disabled | permission | open settings |
Supports deep link `?issue=<id>` from banners.
**Accept** each issue’s check is real and its action works; resolved issues show ✔.
