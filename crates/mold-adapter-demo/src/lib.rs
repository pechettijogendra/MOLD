//! mold-adapter-demo — Example adapter plugin for the "demo" app.
//!
//! This is a reference implementation showing how to build a Mold adapter
//! as a dynamic library. It wraps the in-process FakeAdapter behavior.

use mold_core::{Address, Edit, Element, ElementKind, Tissue, Value};
use mold_plugin_sdk::{Adapter, AdapterError, AdapterResult, Capability};
use std::collections::HashMap;

/// Demo adapter — mimics the FakeAdapter behavior in a dynamic library.
pub struct DemoAdapter;

impl Default for DemoAdapter {
    fn default() -> Self {
        Self
    }
}

impl Adapter for DemoAdapter {
    fn adapter_id(&self) -> &str {
        "demo"
    }

    fn name(&self) -> &str {
        "Demo App"
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::Read, Capability::Write]
    }

    fn enumerate_apps(&self) -> AdapterResult<Vec<String>> {
        Ok(vec!["demo".into()])
    }

    fn read_tissue(&mut self, app_id: &str) -> AdapterResult<Tissue> {
        if app_id != "demo" {
            return Err(AdapterError::ElementNotFound(format!("app not found: {app_id}")));
        }

        let mut tissue = Tissue::new();
        let root = Address::root("demo");
        let canvas = root.clone().child("canvas");
        let frame = canvas.clone().child("frame-1");

        let mut root_el = Element {
            address: root.clone(),
            kind: ElementKind::Window,
            label: Some("Demo app".into()),
            properties: HashMap::new(),
            children: vec![canvas.clone()],
            editable: true,
        };
        let mut canvas_el = Element {
            address: canvas.clone(),
            kind: ElementKind::Canvas,
            label: Some("Main canvas".into()),
            properties: HashMap::new(),
            children: vec![frame.clone()],
            editable: true,
        };
        let frame_el = Element {
            address: frame.clone(),
            kind: ElementKind::Panel,
            label: Some("Frame 1".into()),
            properties: HashMap::from([("fill".into(), Value::Color([0, 128, 255, 255]))]),
            children: Vec::new(),
            editable: true,
        };
        root_el.children = vec![canvas.clone()];
        canvas_el.children = vec![frame.clone()];
        tissue.insert(root_el);
        tissue.insert(canvas_el);
        tissue.insert(frame_el);
        tissue.roots = vec![root];
        Ok(tissue)
    }

    fn read_element(&mut self, addr: &Address) -> AdapterResult<Element> {
        let tissue = self.read_tissue("demo")?;
        tissue.get(addr)
            .cloned()
            .ok_or_else(|| AdapterError::ElementNotFound(addr.to_string()))
    }

    fn apply_edit(&mut self, edit: &Edit) -> AdapterResult<()> {
        match edit {
            Edit::Set { addr, key, value } => {
                let mut tissue = self.read_tissue("demo")?;
                let el = tissue.nodes.get_mut(addr)
                    .ok_or_else(|| AdapterError::ElementNotFound(addr.to_string()))?;
                el.properties.insert(key.clone(), value.clone());
                Ok(())
            }
            _ => Err(AdapterError::NotImplemented),
        }
    }
}

/// The C ABI factory that the plugin loader calls.
#[no_mangle]
pub extern "C" fn mold_plugin_factory() -> mold_plugin_sdk::PluginFactory {
    mold_plugin_sdk::PluginFactory {
        adapter_id: "demo".into(),
        create: demo_adapter_create,
        destroy: demo_adapter_destroy,
    }
}

unsafe extern "C" fn demo_adapter_create() -> *mut std::ffi::c_void {
    let adapter = DemoAdapter::default();
    Box::into_raw(Box::new(adapter)) as *mut std::ffi::c_void
}

unsafe extern "C" fn demo_adapter_destroy(ptr: *mut std::ffi::c_void) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr as *mut DemoAdapter)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_adapter_has_correct_id() {
        let adapter = DemoAdapter;
        assert_eq!(adapter.adapter_id(), "demo");
    }

    #[test]
    fn demo_adapter_supports_read_and_write() {
        let adapter = DemoAdapter;
        let caps = adapter.capabilities();
        assert!(caps.contains(&mold_plugin_sdk::Capability::Read));
        assert!(caps.contains(&mold_plugin_sdk::Capability::Write));
    }
}
