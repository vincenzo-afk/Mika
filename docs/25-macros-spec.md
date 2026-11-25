# 25 — Macros

Deterministic, user-defined action sequences. Same validation and safety as model-driven actions. Schema: `schemas/macro.schema.json`.

## JSON
```json
{ "id":"study-mode","name":"Study Mode","description":"Focus setup","enabled":true,
  "aliases":["study mode","start studying"],
  "on_failure":"stop",
  "actions":[
    {"function":"set_toggle","args":{"setting":"dnd","on":true}},
    {"function":"set_toggle","args":{"setting":"brightness","level":40}},
    {"function":"open_app","args":{"name":"Notes"}} ] }
```
## Rules
- Allowed functions: all except `done`, `fail`; `ask_user` allowed (dictation steps). `type_text` into other apps requires element targeting by text (not id) — ids are per-snapshot; macros use `tap_element{text}` / `type_text{text}` with focus on current input.
- Max 20 actions; names unique; aliases 1–5 phrases (normalized); no alias may collide with fast-path patterns (validation error).
- Validation: `validate_macro(json)` → `{valid, errors[{path,message}], warnings[]}`; errors include unknown function, bad args, denylisted package, collisions, too long.
- Execution: router matches alias/name → `Understanding` → `Executing` per step (policy per step; sensitive steps confirm) → `Verifying` simple (action result Ok). `TaskView.planned_total = actions.len()`; `on_failure`: `stop` (default) | `skip` | `continue`.
- Trace marks `route{kind:macro,id}`.
- Disabled macros excluded from matching.
- Import/export JSON via share sheet (validated on import).
## Out of scope v1
Conditionals/loops, variables, scheduling/triggers (future ADR).
