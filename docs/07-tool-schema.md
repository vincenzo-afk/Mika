# 07 — Tool / Action Schema (`mika-actions`)

Single contract between Needle, Rust core, macros, and the Kotlin executor. Machine-readable: `schemas/tool-call.schema.json`. Generate from serde types with `schemars` and keep the checked-in schema in sync (CI test compares).

## ToolCall (model output)
```json
{ "function": "tap_element", "args": { "id": 13 }, "confidence": 0.82, "reason": "Send button" }
```

## Functions
| function | args | Executes | Policy class |
|---|---|---|---|
| `open_app` | `{name}` or `{package}` | launch intent | normal (denylist checked) |
| `tap_element` | `{id}` or `{text}` | `ACTION_CLICK`, fallback center gesture | classified by target label (see policy) |
| `tap_xy` | `{x,y}` | gesture tap | normal; vision-only targets |
| `long_press` | `{id}` | `ACTION_LONG_CLICK` | normal |
| `type_text` | `{id?, text, submit}` | focus + `ACTION_SET_TEXT`; paste fallback | `submit:true` into messaging = Send class |
| `scroll` | `{direction, id?}` | scroll action or swipe | normal |
| `swipe` | `{x1,y1,x2,y2,ms}` | gesture | normal |
| `back` `home` `recents` | `{}` | global actions | normal |
| `open_notifications` `open_quick_settings` | `{}` | global actions | normal |
| `take_screenshot` | `{}` | global action (API 28+) | normal |
| `set_toggle` | `{setting: wifi|bluetooth|airplane|flashlight|dnd|brightness, on?:bool, level?:0-100}` | Settings panel/intent + tap, or allowed API | normal; airplane = confirm |
| `wait` | `{ms<=3000}` | sleep | normal |
| `read_screen` | `{}` | speak pruned text summary | normal (redacted) |
| `speak` | `{text}` | TTS | normal |
| `ask_user` | `{question}` | TTS + listen for dictated answer | normal |
| `done` | `{summary}` | finish success | — |
| `fail` | `{reason}` | finish failure | — |

## Rust types
```rust
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(tag="function", content="args", rename_all="snake_case")]
pub enum Action { OpenApp{name:Option<String>,package:Option<String>}, TapElement{id:Option<u16>,text:Option<String>},
  TapXy{x:i32,y:i32}, LongPress{id:u16}, TypeText{id:Option<u16>,text:String,#[serde(default)]submit:bool},
  Scroll{direction:Direction,id:Option<u16>}, Swipe{x1:i32,y1:i32,x2:i32,y2:i32,ms:u32},
  Back, Home, Recents, OpenNotifications, OpenQuickSettings, TakeScreenshot,
  SetToggle{setting:Toggle,on:Option<bool>,level:Option<u8>}, Wait{ms:u32}, ReadScreen, Speak{text:String},
  AskUser{question:String}, Done{summary:String}, Fail{reason:String} }
pub struct ToolCall { pub action: Action, pub confidence: f32, pub reason: Option<String> }
pub enum ActionResult { Ok, NotFound, Blocked(String), Failed(String), Timeout }
```
`LoweredAction` = what Kotlin receives: node ids resolved to `{raw_idx, path, view_id, bounds, fallback_xy}`; package names resolved; always includes `step_timeout_ms`.

## Validation pipeline (Rust, before Actuator) — order matters
1. Schema/serde valid; unknown function → reject.
2. References valid: `id` exists in current `PrunedScreen`; coordinates in bounds; `wait<=3000`.
3. Denylist: foreground/target package in denylist → `Blocked(Denylisted)`.
4. Sensitive classification (`10`): keywords on target label/package category → `AwaitingConfirmation`.
5. Password field rule: `type_text` into password node → blocked unless user dictated + confirmed.
6. Rate sanity: ≤ 1 identical action in a row; otherwise loop logic.
7. Emit `policy_decision` trace event.
Macros pass through the **same** pipeline step by step.

## Adding a tool (checklist)
Enum variant + serde tests → regenerate schema → Needle tool list → lowering → Kotlin executor branch + instrumented test → policy classification → trace summary text → UI step title template → docs table above.

## Step title templates (UI-facing, generated in Rust)
`open_app` → “Open {app}” · `tap_element` → “Tap “{label}”” · `type_text` → “Type text” (content shown only if not redacted) · `scroll` → “Scroll {dir}” · `set_toggle` → “Turn {setting} {on|off}” · `read_screen` → “Read screen” · `ask_user` → “Ask: {question}”.
