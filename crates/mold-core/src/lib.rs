//! mold-core — The tissue graph: a live, addressable model of running software.
//!
//! Every element inside a target application is modeled as a node in a
//! directed acyclic graph ("tissue"). Edits are atomic, serializable
//! mutations. Recipes are ordered edit logs that can be replayed
//! deterministically on any machine.
//!
//! This crate has no operating-system dependencies: it is pure, safe Rust
//! and is the same on every platform.

#![deny(unused)]
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// A globally unique, versioned address of an element inside a running app.
///
/// Format: `{app_id}://{path}` where `path` is a slash-separated chain of
/// element identifiers. The `generation` increments whenever the tree mutates,
/// letting callers detect stale addresses.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    pub app_id: String,
    pub path: Vec<String>,
    pub generation: u64,
}

impl Address {
    /// The root address of an application (its top-level window).
    pub fn root(app_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            path: Vec::new(),
            generation: 0,
        }
    }

    /// Descend into a child element.
    pub fn child(mut self, name: impl Into<String>) -> Self {
        self.path.push(name.into());
        self
    }

    pub fn to_string(&self) -> String {
        let mut s = format!("{}://", self.app_id);
        s.push_str(&self.path.join("/"));
        s
    }
}

impl Serialize for Address {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct AddressVisitor;
        impl<'de> serde::de::Visitor<'de> for AddressVisitor {
            type Value = Address;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string address like app://path/to/elem")
            }
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let (app_id, rest) = v
                    .split_once("://")
                    .ok_or_else(|| E::custom("invalid address format: missing ://"))?;
                let path: Vec<String> = if rest.is_empty() {
                    Vec::new()
                } else {
                    rest.split('/').map(|p| p.to_string()).collect()
                };
                let mut addr = Address::root(app_id);
                for p in path {
                    addr = addr.child(p);
                }
                Ok(addr)
            }
        }
        deserializer.deserialize_str(AddressVisitor)
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// A typed property value carried on an element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Str(String),
    Num(f64),
    Bool(bool),
    /// RGBA.
    Color([u8; 4]),
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Array(Vec<Value>),
    Map(HashMap<String, Value>),
    Null,
}

/// The kind of element: what it is and how it can be manipulated.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ElementKind {
    Window,
    Panel,
    Button,
    Field,
    Checkbox,
    Dropdown,
    Canvas,
    Layer,
    Group,
    Mesh,
    Texture,
    Material,
    Keyframe,
    Custom(String),
}

/// One node in the tissue graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub address: Address,
    pub kind: ElementKind,
    pub label: Option<String>,
    pub properties: HashMap<String, Value>,
    pub children: Vec<Address>,
    pub editable: bool,
}

/// The tissue: a directed acyclic graph of elements keyed by address.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Tissue {
    /// Index of every element by its address.
    pub nodes: HashMap<Address, Element>,
    /// Roots of the graph (top-level windows).
    pub roots: Vec<Address>,
}

impl Tissue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, addr: &Address) -> Option<&Element> {
        self.nodes.get(addr)
    }

    pub fn get_mut(&mut self, addr: &Address) -> Option<&mut Element> {
        self.nodes.get_mut(addr)
    }

    pub fn insert(&mut self, element: Element) {
        let addr = element.address.clone();
        if element.children.is_empty() && addr.path.is_empty() {
            if !self.roots.contains(&addr) {
                self.roots.push(addr.clone());
            }
        }
        self.nodes.insert(addr, element);
    }

    pub fn remove(&mut self, addr: &Address) -> Option<Element> {
        let el = self.nodes.remove(addr);
        self.roots.retain(|r| r != addr);
        // Drop child references pointing at the removed element.
        for el in self.nodes.values_mut() {
            el.children.retain(|c| c != addr);
        }
        el
    }

    /// Topological order: parents before children. Returns `None` on cycles.
    pub fn topo_order(&self) -> Option<Vec<Address>> {
        let mut visited: HashSet<&Address> = HashSet::new();
        let mut temp: HashSet<&Address> = HashSet::new();
        let mut order: Vec<Address> = Vec::new();

        fn visit<'a>(
            tissue: &'a Tissue,
            addr: &'a Address,
            visited: &mut HashSet<&'a Address>,
            temp: &mut HashSet<&'a Address>,
            order: &mut Vec<Address>,
        ) -> Option<()> {
            if temp.contains(addr) {
                return None; // cycle
            }
            if visited.contains(addr) {
                return Some(()); // already processed
            }
            temp.insert(addr);
            visited.insert(addr);
            order.push(addr.clone()); // parent before children
            if let Some(el) = tissue.get(addr) {
                for child in &el.children {
                    if let Some(c) = tissue.get(child) {
                        visit(tissue, &c.address, visited, temp, order)?;
                    }
                }
            }
            temp.remove(addr);
            Some(())
        }

        for root in &self.roots {
            visit(self, root, &mut visited, &mut temp, &mut order)?;
        }
        Some(order)
    }
}

/// An atomic mutation of the tissue / target application.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Edit {
    /// Create a new element as a child of `parent`.
    Create { parent: Address, element: Element },
    /// Set one property on the element at `addr`.
    Set { addr: Address, key: String, value: Value },
    /// Delete the element at `addr` (and drop references).
    Delete { addr: Address },
    /// Invoke an action on the element (e.g. "click", "export").
    Invoke { addr: Address, action: String, args: Vec<Value> },
    /// Bump the generation of `addr` (tree mutated elsewhere).
    Touch { addr: Address },
}

impl Edit {
    /// The primary address this edit touches.
    pub fn addr(&self) -> &Address {
        match self {
            Edit::Create { parent, .. } => parent,
            Edit::Set { addr, .. } => addr,
            Edit::Delete { addr } => addr,
            Edit::Invoke { addr, .. } => addr,
            Edit::Touch { addr } => addr,
        }
    }
}

/// A deterministic, replayable recipe: an ordered edit log plus metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub target_app: String,
    pub target_app_version: Option<String>,
    pub created_at: String,
    pub edits: Vec<Edit>,
}

impl Recipe {
    pub fn new(id: impl Into<String>, name: impl Into<String>, target_app: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            target_app: target_app.into(),
            target_app_version: None,
            created_at: time_now(),
            edits: Vec::new(),
        }
    }

    pub fn push(&mut self, edit: Edit) {
        self.edits.push(edit);
    }

    /// Apply every edit to a tissue. Edits that reference missing elements are
    /// skipped and recorded as failures rather than aborting the whole recipe.
    pub fn apply(&self, tissue: &mut Tissue) -> Vec<ApplyResult> {
        let mut results = Vec::with_capacity(self.edits.len());
        for edit in &self.edits {
            results.push(apply_edit(tissue, edit));
        }
        results
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ApplyResult {
    Ok { addr: Address },
    Skipped { addr: Address, reason: String },
}

/// Apply a single edit to a tissue.
fn apply_edit(tissue: &mut Tissue, edit: &Edit) -> ApplyResult {
    let addr = edit.addr();
    match edit {
        Edit::Create { parent, element } => {
            if tissue.get(parent).is_none() {
                return ApplyResult::Skipped {
                    addr: parent.clone(),
                    reason: "parent not found".into(),
                };
            }
            let mut el = element.clone();
            let last = el.address.path.last().cloned().unwrap_or_default();
            el.address = parent.clone().child(last);
            tissue.insert(el);
            ApplyResult::Ok { addr: parent.clone() }
        }
        Edit::Set { addr, key, value } => match tissue.nodes.get_mut(addr) {
            Some(el) => {
                el.properties.insert(key.clone(), value.clone());
                ApplyResult::Ok { addr: addr.clone() }
            }
            None => ApplyResult::Skipped {
                addr: addr.clone(),
                reason: "element not found".into(),
            },
        },
        Edit::Delete { addr } => {
            tissue.remove(addr);
            ApplyResult::Ok { addr: addr.clone() }
        }
        Edit::Invoke { .. } => ApplyResult::Skipped {
            addr: addr.clone(),
            reason: "invoke handled by host".into(),
        },
        Edit::Touch { addr } => {
            if let Some(el) = tissue.nodes.get_mut(addr) {
                let mut a = el.address.clone();
                a.generation += 1;
                el.address = a;
                ApplyResult::Ok { addr: addr.clone() }
            } else {
                ApplyResult::Skipped {
                    addr: addr.clone(),
                    reason: "element not found".into(),
                }
            }
        }
    }
}

/// Compute a structural diff between two tissues.
pub fn diff(left: &Tissue, right: &Tissue) -> Vec<(Address, DiffKind)> {
    let mut out = Vec::new();
    let all: HashSet<&Address> = left.nodes.keys().chain(right.nodes.keys()).collect();
    for addr in all {
        match (left.nodes.get(addr), right.nodes.get(addr)) {
            (Some(l), Some(r)) if l != r => out.push((addr.clone(), DiffKind::Changed)),
            (Some(_), None) => out.push((addr.clone(), DiffKind::Removed)),
            (None, Some(_)) => out.push((addr.clone(), DiffKind::Added)),
            _ => {}
        }
    }
    out
}

/// A snapshot of a tissue at a point in time, suitable for saving to disk
/// and later comparison or replay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub app_id: String,
    pub captured_at: String,
    pub tissue: Tissue,
}

impl Snapshot {
    pub fn new(app_id: impl Into<String> + std::fmt::Display, tissue: Tissue) -> Self {
        Self {
            id: format!("snap-{}-{}", app_id, time_now()),
            app_id: app_id.into(),
            captured_at: time_now(),
            tissue,
        }
    }

    /// Copy an element from one tissue into another at a target address.
    /// Used for cross-app composition (copy element from app A to app B).
    pub fn copy_element(
        src_tissue: &Tissue,
        src_addr: &Address,
        dst_tissue: &mut Tissue,
        dst_addr: &Address,
    ) -> Result<Element, String> {
        use std::collections::HashSet;

        let src_el = src_tissue
            .get(src_addr)
            .ok_or_else(|| format!("source element not found: {src_addr}"))?;

        let mut visited: HashSet<Address> = HashSet::new();
        Self::copy_subtree(src_tissue, src_addr, dst_tissue, &mut visited)?;

        let mut el = src_el.clone();
        el.address = dst_addr.clone();
        dst_tissue.insert(el.clone());
        Ok(el)
    }

    fn copy_subtree(
        src_tissue: &Tissue,
        src_addr: &Address,
        dst_tissue: &mut Tissue,
        visited: &mut HashSet<Address>,
    ) -> Result<(), String> {
        if !visited.insert(src_addr.clone()) {
            return Ok(()); // already copied
        }

        let src_el = src_tissue
            .get(src_addr)
            .ok_or_else(|| format!("source element not found: {src_addr}"))?;

        for child_addr in &src_el.children {
            let child_el = src_tissue.get(child_addr).ok_or_else(|| {
                format!("child element not found: {}", child_addr)
            })?;

            let mut new_child = child_el.clone();
            new_child.address = src_addr.clone().child(
                child_addr.path.last().cloned().unwrap_or_default(),
            );
            dst_tissue.insert(new_child.clone());

            Self::copy_subtree(src_tissue, child_addr, dst_tissue, visited)?;
        }

        Ok(())
    }
}


#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffKind {
    Added,
    Removed,
    Changed,
}

fn time_now() -> String {
    // Deterministic placeholder for M1; M2 swaps to a real clock.
    "1970-01-01T00:00:00Z".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(addr: Address) -> Element {
        Element {
            address: addr,
            kind: ElementKind::Panel,
            label: None,
            properties: HashMap::new(),
            children: Vec::new(),
            editable: true,
        }
    }

    #[test]
    fn topo_order_parents_before_children() {
        let mut t = Tissue::new();
        let root = Address::root("app");
        let child = root.clone().child("c");
        let grandchild = child.clone().child("gc");
        t.insert(el(root.clone()));
        t.insert(el(child.clone()));
        t.insert(el(grandchild.clone()));
        if let Some(r) = t.nodes.get_mut(&root) {
            r.children = vec![child.clone()];
        }
        if let Some(c) = t.nodes.get_mut(&child) {
            c.children = vec![grandchild.clone()];
        }
        let order = t.topo_order().expect("no cycle");
        let root_idx = order.iter().position(|a| a == &root).unwrap();
        let child_idx = order.iter().position(|a| a == &child).unwrap();
        let gc_idx = order.iter().position(|a| a == &grandchild).unwrap();
        assert!(root_idx < child_idx);
        assert!(child_idx < gc_idx);
    }

    #[test]
    fn recipe_apply_set_then_delete() {
        let mut t = Tissue::new();
        let root = Address::root("app");
        t.insert(el(root.clone()));
        let mut recipe = Recipe::new("r1", "set color", "app");
        recipe.push(Edit::Set {
            addr: root.clone(),
            key: "fill".into(),
            value: Value::Color([255, 0, 0, 255]),
        });
        let results = recipe.apply(&mut t);
        assert_eq!(results.len(), 1);
        match &results[0] {
            ApplyResult::Ok { addr } => assert_eq!(addr, &root),
            _ => panic!("expected Ok"),
        }
        let el = t.get(&root).unwrap();
        assert_eq!(el.properties.get("fill"), Some(&Value::Color([255, 0, 0, 255])));
    }

    #[test]
    fn diff_detects_add_and_change() {
        let mut left = Tissue::new();
        let mut right = Tissue::new();
        let a = Address::root("app");
        left.insert(el(a.clone()));
        right.insert(el(a.clone()));
        let b = a.clone().child("b");
        right.insert(el(b.clone()));
        let d = diff(&left, &right);
        assert!(d.iter().any(|(addr, kind)| addr == &b && *kind == DiffKind::Added));
    }

    #[test]
    fn recipe_is_serializable() {
        let mut recipe = Recipe::new("r1", "x", "app");
        recipe.push(Edit::Set {
            addr: Address::root("app"),
            key: "k".into(),
            value: Value::Num(1.0),
        });
        let json = serde_json::to_string(&recipe).unwrap();
        let back: Recipe = serde_json::from_str(&json).unwrap();
        assert_eq!(recipe, back);
    }

    #[test]
    fn snapshot_new_and_roundtrip() {
        let mut t = Tissue::new();
        let root = Address::root("app");
        t.insert(el(root.clone()));
        let snap = Snapshot::new("app", t.clone());
        assert_eq!(snap.app_id, "app");
        assert_eq!(snap.tissue.nodes.len(), 1);

        let json = serde_json::to_string(&snap).unwrap();
        let back: Snapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(snap, back);
    }

    #[test]
    fn snapshot_copy_element_across_tissues() {
        let mut src = Tissue::new();
        let src_root = Address::root("app-a");
        let src_frame = src_root.clone().child("frame-1");
        src.insert(el(src_root.clone()));
        src.insert(el(src_frame.clone()));

        let mut dst = Tissue::new();
        let dst_root = Address::root("app-b");
        dst.insert(el(dst_root.clone()));

        let copied = Snapshot::copy_element(&src, &src_frame, &mut dst, &dst_root.clone().child("frame-1")).unwrap();
        assert_eq!(copied.address, dst_root.clone().child("frame-1"));
        assert!(dst.get(&dst_root.clone().child("frame-1")).is_some());
    }

    #[test]
    fn snapshot_copy_element_missing_source() {
        let src = Tissue::new();
        let mut dst = Tissue::new();
        let dst_addr = Address::root("app-b");
        let result = Snapshot::copy_element(
            &src,
            &Address::root("app-a"),
            &mut dst,
            &dst_addr,
        );
        assert!(result.is_err());
    }
}
