#![forbid(unsafe_code)]
//! Accessibility tree pruner: `RawUiTree` -> `PrunedScreen` (`docs/06-ui-pruner-spec.md`).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use mika_actions::{Bounds, ResolvedNode};
use serde::{Deserialize, Serialize};

/// Maximum label length in characters after pruning.
pub const MAX_LABEL_CHARS: usize = 80;
/// Maximum number of nodes retained in `PrunedScreen`.
pub const MAX_PRUNED_NODES: usize = 120;

/// Raw accessibility node flattened from Android's `AccessibilityNodeInfo` tree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawNode {
    pub idx: u32,
    pub parent: i32,
    pub class_name: String,
    pub package: String,
    pub text: Option<String>,
    pub content_desc: Option<String>,
    pub hint: Option<String>,
    pub view_id: Option<String>,
    /// `[left, top, right, bottom]` in screen pixels.
    pub bounds: [i32; 4],
    pub clickable: bool,
    pub long_clickable: bool,
    pub scrollable: bool,
    pub editable: bool,
    pub checkable: bool,
    pub checked: bool,
    pub enabled: bool,
    pub focused: bool,
    pub visible: bool,
    pub password: bool,
}

/// Raw accessibility tree snapshot from Kotlin `Observer::capture_ui`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawUiTree {
    pub nodes: Vec<RawNode>,
    pub screen_w: i32,
    pub screen_h: i32,
    pub package: String,
    pub ts_ms: u64,
}

/// Semantic UI role inferred from `RawNode` class name and flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Button,
    Text,
    Input,
    Checkbox,
    Switch,
    List,
    Image,
    Tab,
    Link,
    Other,
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Button => "button",
            Self::Text => "text",
            Self::Input => "input",
            Self::Checkbox => "checkbox",
            Self::Switch => "switch",
            Self::List => "list",
            Self::Image => "image",
            Self::Tab => "tab",
            Self::Link => "link",
            Self::Other => "other",
        };
        f.write_str(s)
    }
}

/// Compact boolean flags for a pruned node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Flags {
    pub clickable: bool,
    pub long_clickable: bool,
    pub scrollable: bool,
    pub editable: bool,
    pub checkable: bool,
    pub checked: bool,
    pub enabled: bool,
    pub focused: bool,
    pub password: bool,
}

impl Flags {
    pub fn is_interactive(self) -> bool {
        self.clickable || self.long_clickable || self.scrollable || self.editable || self.checkable
    }
}

/// Scrollability summary for the current screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScrollHint {
    pub has_scrollable: bool,
}

/// Single pruned node with stable per-snapshot `id` (`1..=N`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PNode {
    pub id: u16,
    pub role: Role,
    pub label: String,
    pub bounds: [i32; 4],
    pub flags: Flags,
    pub raw_idx: u32,
    pub view_id: Option<String>,
}

/// Pruned, token-cheap, ID-addressable screen representation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrunedScreen {
    pub package: String,
    pub screen_w: i32,
    pub screen_h: i32,
    pub nodes: Vec<PNode>,
    pub screen_hash: u64,
    pub scroll_hint: ScrollHint,
}

impl PrunedScreen {
    /// Finds a pruned node by its per-snapshot `NodeId`.
    pub fn get(&self, id: u16) -> Option<&PNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Resolves a `NodeId` into a `ResolvedNode` for Kotlin `ActionExecutor`.
    pub fn resolve_node(&self, id: u16) -> Option<ResolvedNode> {
        let node = self.get(id)?;
        let bounds = Bounds {
            left: node.bounds[0],
            top: node.bounds[1],
            right: node.bounds[2],
            bottom: node.bounds[3],
        };
        Some(ResolvedNode {
            raw_idx: node.raw_idx,
            path: Vec::new(),
            view_id: node.view_id.clone(),
            bounds,
            fallback_xy: (bounds.center_x(), bounds.center_y()),
        })
    }

    /// Renders compact text lines for model prompts (`docs/06-ui-pruner-spec.md`).
    pub fn to_prompt_text(&self) -> String {
        let mut out = String::with_capacity(self.nodes.len() * 48 + 40);
        let _ = writeln!(
            out,
            "app={} screen={}x{}",
            self.package, self.screen_w, self.screen_h
        );
        for n in &self.nodes {
            let _ = write!(out, "[{}] {}", n.id, n.role);
            if !n.label.is_empty() {
                let escaped = n.label.replace('"', "\\\"");
                let _ = write!(out, " \"{escaped}\"");
            }
            let _ = write!(
                out,
                " ({},{},{},{})",
                n.bounds[0], n.bounds[1], n.bounds[2], n.bounds[3]
            );
            if n.flags.focused {
                out.push_str(" focused");
            }
            if n.flags.checked {
                out.push_str(" checked");
            }
            if n.flags.scrollable {
                out.push_str(" scrollable");
            }
            if n.flags.enabled && n.flags.is_interactive() {
                out.push_str(" enabled");
            }
            out.push('\n');
        }
        out
    }
}

struct KeptNode {
    idx: u32,
    label: String,
    bounds: [i32; 4],
    flags: Flags,
    role: Role,
    view_id: Option<String>,
}

/// Prunes a `RawUiTree` into a `PrunedScreen`.
pub fn prune(tree: &RawUiTree) -> PrunedScreen {
    let w = tree.screen_w.max(1);
    let h = tree.screen_h.max(1);
    let n_raw = tree.nodes.len();

    // Fast dense lookup table when `raw.idx` fits in `0..n_raw`, with HashMap fallback for sparse IDs.
    let is_dense = tree
        .nodes
        .iter()
        .enumerate()
        .all(|(i, n)| n.idx as usize == i);
    let sparse_by_idx: HashMap<u32, usize> = if is_dense {
        HashMap::new()
    } else {
        tree.nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.idx, i))
            .collect()
    };

    // Step 1 & 2: filter visible, non-zero, on-screen, and meaningful nodes.
    let mut kept: Vec<KeptNode> = Vec::with_capacity(n_raw.min(MAX_PRUNED_NODES * 2));
    let mut has_scrollable = false;

    for n in &tree.nodes {
        if !n.visible {
            continue;
        }
        let [l, t, r, b] = n.bounds;
        if r <= l || b <= t || r <= 0 || b <= 0 || l >= w || t >= h {
            continue;
        }
        let clamped = [l.clamp(0, w), t.clamp(0, h), r.clamp(0, w), b.clamp(0, h)];
        if clamped[2] <= clamped[0] || clamped[3] <= clamped[1] {
            continue;
        }

        let flags = Flags {
            clickable: n.clickable,
            long_clickable: n.long_clickable,
            scrollable: n.scrollable,
            editable: n.editable,
            checkable: n.checkable,
            checked: n.checked,
            enabled: n.enabled,
            focused: n.focused,
            password: n.password,
        };
        if flags.scrollable {
            has_scrollable = true;
        }

        // Step 6: redact password fields immediately.
        let raw_label = if n.password {
            "[REDACTED]".to_string()
        } else {
            extract_label(n)
        };

        if !flags.is_interactive() && raw_label.is_empty() {
            continue;
        }

        let role = infer_role(n, &flags);
        kept.push(KeptNode {
            idx: n.idx,
            label: raw_label,
            bounds: clamped,
            flags,
            role,
            view_id: n.view_id.clone(),
        });
    }

    // Step 4: merge non-interactive text node into direct clickable parent without own label.
    let parent_is_clickable_empty: HashSet<u32> = kept
        .iter()
        .filter(|k| k.flags.clickable && k.label.is_empty())
        .map(|k| k.idx)
        .collect();

    let mut merged_into_parent: HashMap<u32, Vec<String>> =
        HashMap::with_capacity(parent_is_clickable_empty.len());
    let mut drop_children: HashSet<u32> = HashSet::new();

    if !parent_is_clickable_empty.is_empty() {
        for k in &kept {
            if !k.flags.is_interactive() && !k.label.is_empty() {
                let raw_pos = if is_dense {
                    Some(k.idx as usize)
                } else {
                    sparse_by_idx.get(&k.idx).copied()
                };
                if let Some(raw) = raw_pos.and_then(|pos| tree.nodes.get(pos)) {
                    if raw.parent >= 0 {
                        let p_idx = raw.parent as u32;
                        if parent_is_clickable_empty.contains(&p_idx) {
                            merged_into_parent
                                .entry(p_idx)
                                .or_default()
                                .push(k.label.clone());
                            drop_children.insert(k.idx);
                        }
                    }
                }
            }
        }
    }

    // Apply merged labels and drop consumed children, deduplicating by (label, bounds) hash.
    let mut seen_dedup: HashSet<u64> = HashSet::with_capacity(kept.len());
    let mut candidates: Vec<PNode> = Vec::with_capacity(kept.len().min(MAX_PRUNED_NODES));

    for k in kept {
        if drop_children.contains(&k.idx) {
            continue;
        }
        let label = if let Some(parts) = merged_into_parent.get(&k.idx) {
            if k.flags.password {
                "[REDACTED]".to_string()
            } else {
                parts.join(" ")
            }
        } else {
            k.label
        };
        // Step 8a: truncate label to 80 chars.
        let label = truncate_chars(&label, MAX_LABEL_CHARS);

        // Step 5: deduplicate identical (label, bounds) via 64-bit hash (no String clone).
        if !seen_dedup.insert(dedup_hash(&label, k.bounds)) {
            continue;
        }

        candidates.push(PNode {
            id: 0,
            role: k.role,
            label,
            bounds: k.bounds,
            flags: k.flags,
            raw_idx: k.idx,
            view_id: k.view_id,
        });
    }

    // Step 8b: cap to 120 nodes (prefer interactive, then nearest viewport center).
    if candidates.len() > MAX_PRUNED_NODES {
        let cx = w / 2;
        let cy = h / 2;
        candidates.sort_by_key(|n| {
            let interactive_rank = if n.flags.is_interactive() { 0 } else { 1 };
            let nx = (n.bounds[0] + n.bounds[2]) / 2;
            let ny = (n.bounds[1] + n.bounds[3]) / 2;
            let dist = (nx - cx).abs() + (ny - cy).abs();
            (interactive_rank, dist)
        });
        candidates.truncate(MAX_PRUNED_NODES);
    }

    // Step 7: sort in reading order (top->bottom, left->right) and assign 1-based u16 NodeId.
    candidates.sort_by_key(|n| (n.bounds[1], n.bounds[0], n.raw_idx));
    for (i, node) in candidates.iter_mut().enumerate() {
        node.id = (i + 1) as u16;
    }

    let screen_hash = compute_screen_hash(&tree.package, &candidates);

    PrunedScreen {
        package: tree.package.clone(),
        screen_w: tree.screen_w,
        screen_h: tree.screen_h,
        nodes: candidates,
        screen_hash,
        scroll_hint: ScrollHint { has_scrollable },
    }
}

fn extract_label(n: &RawNode) -> String {
    for s in [&n.text, &n.content_desc, &n.hint].into_iter().flatten() {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    String::new()
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    s.chars().take(max_chars).collect()
}

fn infer_role(n: &RawNode, flags: &Flags) -> Role {
    let cls = n.class_name.as_str();
    if flags.editable || cls.contains("EditText") {
        Role::Input
    } else if cls.contains("Switch") || cls.contains("ToggleButton") {
        Role::Switch
    } else if flags.checkable || cls.contains("CheckBox") || cls.contains("RadioButton") {
        Role::Checkbox
    } else if flags.scrollable
        || cls.contains("RecyclerView")
        || cls.contains("ListView")
        || cls.contains("ScrollView")
    {
        Role::List
    } else if cls.contains("Tab") {
        Role::Tab
    } else if cls.contains("ImageButton") || (cls.contains("ImageView") && !flags.clickable) {
        if flags.clickable {
            Role::Button
        } else {
            Role::Image
        }
    } else if flags.clickable || cls.contains("Button") {
        Role::Button
    } else if cls.contains("TextView") {
        Role::Text
    } else {
        Role::Other
    }
}

fn dedup_hash(label: &str, bounds: [i32; 4]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in label.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    for coord in bounds {
        for b in coord.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// Deterministic 64-bit FNV-1a hash of package + node ids, labels, and bounds quantized to 8px.
fn compute_screen_hash(package: &str, nodes: &[PNode]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    mix(package.as_bytes());
    for n in nodes {
        mix(&n.id.to_le_bytes());
        mix(n.label.as_bytes());
        for coord in n.bounds {
            let q = coord / 8;
            mix(&q.to_le_bytes());
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_node(idx: u32, parent: i32) -> RawNode {
        RawNode {
            idx,
            parent,
            class_name: "android.widget.TextView".into(),
            package: "com.example.app".into(),
            text: None,
            content_desc: None,
            hint: None,
            view_id: None,
            bounds: [0, 0, 100, 50],
            clickable: false,
            long_clickable: false,
            scrollable: false,
            editable: false,
            checkable: false,
            checked: false,
            enabled: true,
            focused: false,
            visible: true,
            password: false,
        }
    }

    #[test]
    fn drops_invisible_zero_area_and_offscreen() {
        let mut invisible = raw_node(1, 0);
        invisible.visible = false;
        invisible.text = Some("Hidden".into());

        let mut zero_area = raw_node(2, 0);
        zero_area.bounds = [10, 10, 10, 50];
        zero_area.text = Some("Zero".into());

        let mut offscreen = raw_node(3, 0);
        offscreen.bounds = [1100, 10, 1200, 50];
        offscreen.text = Some("Off".into());

        let mut valid = raw_node(4, 0);
        valid.text = Some("Visible".into());
        valid.bounds = [10, 10, 200, 60];

        let tree = RawUiTree {
            nodes: vec![invisible, zero_area, offscreen, valid],
            screen_w: 1080,
            screen_h: 2400,
            package: "com.example.app".into(),
            ts_ms: 100,
        };
        let pruned = prune(&tree);
        assert_eq!(pruned.nodes.len(), 1);
        assert_eq!(pruned.nodes[0].label, "Visible");
        assert_eq!(pruned.nodes[0].id, 1);
    }

    #[test]
    fn redacts_password_fields_completely() {
        let mut pw = raw_node(1, 0);
        pw.class_name = "android.widget.EditText".into();
        pw.editable = true;
        pw.password = true;
        pw.text = Some("super_secret_123".into());
        pw.bounds = [50, 100, 500, 200];

        let tree = RawUiTree {
            nodes: vec![pw],
            screen_w: 1080,
            screen_h: 2400,
            package: "com.example.auth".into(),
            ts_ms: 100,
        };
        let pruned = prune(&tree);
        assert_eq!(pruned.nodes.len(), 1);
        assert_eq!(pruned.nodes[0].label, "[REDACTED]");
        let prompt = pruned.to_prompt_text();
        assert!(!prompt.contains("super_secret_123"));
        assert!(prompt.contains("[REDACTED]"));
    }

    #[test]
    fn merges_text_child_into_clickable_parent() {
        let mut parent = raw_node(1, 0);
        parent.class_name = "android.widget.LinearLayout".into();
        parent.clickable = true;
        parent.bounds = [50, 100, 500, 200];

        let mut child = raw_node(2, 1);
        child.text = Some("Send".into());
        child.bounds = [60, 110, 200, 190];

        let tree = RawUiTree {
            nodes: vec![parent, child],
            screen_w: 1080,
            screen_h: 2400,
            package: "com.example.chat".into(),
            ts_ms: 100,
        };
        let pruned = prune(&tree);
        assert_eq!(pruned.nodes.len(), 1);
        assert_eq!(pruned.nodes[0].label, "Send");
        assert!(pruned.nodes[0].flags.clickable);
    }

    #[test]
    fn deduplicates_and_caps_at_120_with_unique_ids() {
        let mut nodes = Vec::new();
        for i in 0..150u32 {
            let mut n = raw_node(i + 1, 0);
            n.clickable = i % 2 == 0;
            n.text = Some(format!("Item {i}"));
            let y = (i as i32) * 15;
            n.bounds = [10, y, 500, y + 12];
            nodes.push(n);
        }
        // Add an exact duplicate of Item 0.
        let mut dup = raw_node(999, 0);
        dup.clickable = true;
        dup.text = Some("Item 0".into());
        dup.bounds = [10, 0, 500, 12];
        nodes.push(dup);

        let tree = RawUiTree {
            nodes,
            screen_w: 1080,
            screen_h: 2400,
            package: "com.example.list".into(),
            ts_ms: 100,
        };
        let pruned = prune(&tree);
        assert_eq!(pruned.nodes.len(), MAX_PRUNED_NODES);
        let ids: HashSet<u16> = pruned.nodes.iter().map(|n| n.id).collect();
        assert_eq!(ids.len(), MAX_PRUNED_NODES);
    }

    #[test]
    fn resolves_node_to_bounds_and_center() {
        let mut btn = raw_node(7, 0);
        btn.class_name = "android.widget.Button".into();
        btn.clickable = true;
        btn.text = Some("OK".into());
        btn.view_id = Some("com.example:id/ok".into());
        btn.bounds = [100, 200, 300, 400];

        let tree = RawUiTree {
            nodes: vec![btn],
            screen_w: 1080,
            screen_h: 2400,
            package: "com.example".into(),
            ts_ms: 100,
        };
        let pruned = prune(&tree);
        let resolved = pruned.resolve_node(1).unwrap();
        assert_eq!(resolved.raw_idx, 7);
        assert_eq!(resolved.fallback_xy, (200, 300));
        assert_eq!(resolved.view_id.as_deref(), Some("com.example:id/ok"));
    }
}
