//! mold-plugin-loader — Dynamic plugin loading for Mold adapters.
//!
//! Loads adapter .dll/.so files via `libloading` and instantiates the
/// adapter trait object through the C ABI `mold_plugin_factory` symbol.

use mold_core::{Edit, Tissue};
use mold_plugin_sdk::{AdapterError, AdapterResult, PluginFactory};
use libloading::Library;
use std::collections::HashMap;
use std::sync::Mutex;
use thiserror::Error;

/// Error type for the plugin loader.
#[derive(Error, Debug)]
pub enum LoaderError {
    #[error("library not found: {0}")]
    LibraryNotFound(String),
    #[error("load failed: {0}")]
    LoadFailed(String),
    #[error("symbol not found: {0}")]
    SymbolNotFound(String),
    #[error("adapter error: {0}")]
    Adapter(#[from] AdapterError),
}

/// A loaded plugin with its factory and manifest.
pub struct LoadedPlugin {
    pub library: Library,
    pub factory: PluginFactory,
    pub manifest: mold_plugin_sdk::PluginManifest,
}

/// The plugin loader — manages loaded adapter libraries.
///
/// Adapters are stored as raw `*mut c_void` pointers because `dyn Adapter`
/// is not FFI-safe. The factory's create/destroy function pointers are used
/// to manage the adapter lifetime.
pub struct PluginLoader {
    plugins: Mutex<HashMap<String, LoadedPlugin>>,
    adapters: Mutex<HashMap<String, *mut std::ffi::c_void>>,
}

impl PluginLoader {
    pub fn new() -> Self {
        Self {
            plugins: Mutex::new(HashMap::new()),
            adapters: Mutex::new(HashMap::new()),
        }
    }

    /// Load a plugin from a .dll/.so file path.
    pub fn load(&self, path: &std::path::Path) -> Result<String, LoaderError> {
        let library = unsafe { Library::new(path) }
            .map_err(|e| LoaderError::LoadFailed(e.to_string()))?;

        let factory_symbol: libloading::Symbol<'_, PluginFactory> = unsafe {
            library.get(mold_plugin_sdk::MOLD_PLUGIN_FACTORY_SYMBOL.as_bytes())
                .map_err(|_| LoaderError::SymbolNotFound(mold_plugin_sdk::MOLD_PLUGIN_FACTORY_SYMBOL.to_string()))?
        };

        let factory = (*factory_symbol).clone();

        // Create the adapter instance via the factory
        let adapter_ptr = unsafe { (factory.create)() };
        if adapter_ptr.is_null() {
            return Err(LoaderError::LoadFailed("factory returned null pointer".into()));
        }

        // Get adapter_id from the factory
        let adapter_id = factory.adapter_id.clone();

        // Store the library (must stay alive for the adapter to work)
        self.plugins.lock().unwrap().insert(adapter_id.clone(), LoadedPlugin {
            library,
            factory,
            manifest: mold_plugin_sdk::default_manifest(),
        });

        // Store the adapter instance pointer
        self.adapters.lock().unwrap().insert(adapter_id.clone(), adapter_ptr);

        Ok(adapter_id)
    }

    /// Unload a plugin by adapter ID.
    pub fn unload(&self, adapter_id: &str) -> Result<(), LoaderError> {
        if let Some(plugin) = self.plugins.lock().unwrap().get(adapter_id) {
            if let Some(ptr) = self.adapters.lock().unwrap().remove(adapter_id) {
                unsafe { (plugin.factory.destroy)(ptr); }
            }
        }
        self.plugins.lock().unwrap().remove(adapter_id);
        Ok(())
    }

    /// List all loaded plugin adapter IDs.
    pub fn list_adapters(&self) -> Vec<String> {
        self.adapters.lock().unwrap().keys().cloned().collect()
    }

    /// Read tissue through a specific adapter.
    ///
    /// Returns `NotImplemented` because calling adapter methods through raw
    /// pointers requires C ABI method wrappers (planned for M5.5).
    pub fn read_tissue(&self, _adapter_id: &str, _app_id: &str) -> AdapterResult<Tissue> {
        Err(AdapterError::NotImplemented)
    }

    /// Execute an edit through a specific adapter.
    ///
    /// Returns `NotImplemented` because calling adapter methods through raw
    /// pointers requires C ABI method wrappers (planned for M5.5).
    pub fn apply_edit(&self, _adapter_id: &str, _edit: &Edit) -> AdapterResult<()> {
        Err(AdapterError::NotImplemented)
    }
}

impl Default for PluginLoader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_starts_empty() {
        let loader = PluginLoader::new();
        assert!(loader.list_adapters().is_empty());
    }
}
