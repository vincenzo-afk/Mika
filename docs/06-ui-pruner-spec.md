# 06 — UI Pruner (`mika-pruner`)

## Purpose
Turn the raw accessibility tree (hundreds–thousands of nodes) into a minimal, token-cheap, ID-addressable representation. Target: < 100 µs typical, 70–95% token reduction (reference: Sol-Next, unverified).

## Input: `RawUiTree` (from Kotlin)
Flat array (parent index, not recursive objects — cheap over FFI):
```rust
pub struct RawNode {
    pub idx: u32, pub parent: i32,
    pub class_name: String, pub package: String,
    pub text: Option<String>, pub content_desc: Option<String>, pub hint: Option<String>,
    pub view_id: Option<String>,            // resource id
    pub bounds: [i32;4],                    // left, top, right, bottom (screen px)
    pub clickable: bool, pub long_clickable: bool, pub scrollable: bool,
    pub editable: bool, pub checkable: bool, pub checked: bool,
    pub enabled: bool, pub focused: bool, pub visible: bool,
    pub password: bool,
}
pub struct RawUiTree { pub nodes: Vec<RawNode>, pub screen_w: i32, pub screen_h: i32, pub package: String, pub ts_ms: u64 }
```

## Algorithm
1. Drop nodes with `!visible`, zero-area bounds, or fully off-screen.
2. Keep node if: clickable | long_clickable | scrollable | editable | checkable, OR has non-empty text/content_desc/hint.
3. Collapse wrappers: container with exactly one kept child and no own text/actions -> replaced by child.
4. Merge text: a non-interactive text node inside a clickable parent -> becomes the parent's label.
5. De-duplicate identical (label, bounds).
6. Redact: `password == true` -> text replaced with `[REDACTED]`; never send contents anywhere.
7. Assign stable `NodeId` (u16) in reading order (top->bottom, left->right) per snapshot; keep map NodeId -> raw idx for action resolution.
8. Truncate labels to 80 chars; cap output to 120 nodes (prefer interactive, then nearest viewport center).
9. Compute `screen_hash` (xxhash of ids+labels+bounds quantized to 8px) for change detection/loop detection.

## Output: `PrunedScreen`
```rust
pub struct PrunedScreen { pub package: String, pub nodes: Vec<PNode>, pub screen_hash: u64, pub scroll_hint: ScrollHint }
pub struct PNode { pub id: u16, pub role: Role, pub label: String, pub bounds:[i32;4], pub flags: Flags }
```
Roles: `Button, Text, Input, Checkbox, Switch, List, Image, Tab, Link, Other`.

## Text rendering for models (one line per node)
```
[12] button "Send" (880,2150,1020,2290) enabled
[13] input "Message" (100,2150,860,2290) focused
[14] text "Hey, are you free tonight?" (60,1800,700,1880)
[15] list scrollable (0,300,1080,2100)
```
Compact, stable, parseable. Header: `app=<package> screen=<w>x<h>`.

## Tests
- Fixtures in `fixtures/trees/*.json` (dump real screens: Settings, WhatsApp-like chat, browser, launcher).
- Property tests: ids unique, bounds within screen, idempotent (prune(prune(x)) stable), password never leaks.
- Benchmarks via `criterion`; fail CI if median > 500 µs on reference laptop.
