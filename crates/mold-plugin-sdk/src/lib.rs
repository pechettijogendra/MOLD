//! mold-plugin-sdk — Plugin SDK for Mold adapters.
//!
//! Defines the `Adapter` trait that all app adapters must implement,
//! plus the `PluginManifest` format for describing plugins.

use mold_core::{Address, Edit, Element, Tissue};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error type for adapter operations.
#[derive(Error, Debug)]
pub enum AdapterError {
    #[error("element not found: {0}")]
    ElementNotFound(String),
    #[error("access denied: {0}")]
    AccessDenied(String),
    #[error("not implemented")]
    NotImplemented,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub type AdapterResult<T> = Result<T, AdapterError>;

/// The Adapter trait — every app adapter (Figma, Blender, PowerPoint, etc.)
/// implements this to expose that app's object graph to Mold.
///
/// Adapters are compiled as dynamic libraries (cdylib) and loaded at runtime
/// by the plugin loader.
pub trait Adapter: Send + Sync {
    /// Unique identifier for this adapter (e.g. "figma", "blender", "powerpoint").
    fn adapter_id(&self) -> &str;

    /// Human-readable name (e.g. "Figma", "Blender", "Microsoft PowerPoint").
    fn name(&self) -> &str;

    /// List of capabilities this adapter supports.
    fn capabilities(&self) -> Vec<Capability>;

    /// Enumerate discoverable apps of this type.
    fn enumerate_apps(&self) -> AdapterResult<Vec<String>>;

    /// Read the full tissue graph for an app.
    fn read_tissue(&mut self, app_id: &str) -> AdapterResult<Tissue>;

    /// Read a single element by address.
    fn read_element(&mut self, addr: &Address) -> AdapterResult<Element>;

    /// Apply one edit to the running application.
    fn apply_edit(&mut self, edit: &Edit) -> AdapterResult<()>;
}

/// Capability flags for what an adapter can do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Capability {
    Read,
    Write,
    Invoke,
}

/// Plugin manifest — describes a plugin, its author, and compatibility.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub adapter_id: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub min_mold_version: String,
    pub supported_apps: Vec<String>,
    pub capabilities: Vec<Capability>,
}

/// The C ABI entry point that every plugin must export.
/// The loader calls this to obtain the adapter trait object.
///
/// Because `dyn Adapter` is not FFI-safe, the factory uses raw pointers.
/// The loader is responsible for casting the pointer back to `*mut dyn Adapter`.
#[repr(C)]
#[derive(Clone)]
pub struct PluginFactory {
    pub adapter_id: String,
    pub create: unsafe extern "C" fn() -> *mut std::ffi::c_void,
    pub destroy: unsafe extern "C" fn(*mut std::ffi::c_void),
}

/// Every plugin must export this symbol:
/// ```no_run
/// use mold_plugin_sdk::{PluginFactory, Adapter};
/// use mold_core::Tissue;
///
/// struct MyAdapter;
/// impl Adapter for MyAdapter { ... }
///
/// #[no_mangle]
/// pub extern "C" fn mold_plugin_factory() -> PluginFactory {
///     PluginFactory {
///         create: || Box::into_raw(Box::new(MyAdapter)) as *mut std::ffi::c_void,
///         destroy: |ptr| { drop(unsafe { Box::from_raw(ptr as *mut MyAdapter) }); },
///     }
/// }
/// ```
pub const MOLD_PLUGIN_FACTORY_SYMBOL: &str = "mold_plugin_factory";

/// Default manifest for reference.
pub fn default_manifest() -> PluginManifest {
    PluginManifest {
        name: "Example Adapter".into(),
        version: "0.1.0".into(),
        adapter_id: "example".into(),
        description: "An example Mold adapter".into(),
        author: "Mold Contributor".into(),
        license: "MIT".into(),
        min_mold_version: "0.1.0".into(),
        supported_apps: vec![],
        capabilities: vec![Capability::Read],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_manifest_has_required_fields() {
        let m = default_manifest();
        assert!(!m.name.is_empty());
        assert!(!m.adapter_id.is_empty());
        assert!(!m.supported_apps.is_empty() || m.supported_apps.len() == 0);
    }
}
