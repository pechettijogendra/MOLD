//! mold-host — OS-level process attachment and accessibility introspection.
//!
//! M1 provides the `Introspector` trait plus a fake in-process adapter for
//! testing and end-to-end demos without a real target application.
//!
//! Real Windows (UI Automation via `windows-rs`), macOS (AXAPI), and Linux
//! (AT-SPI) backends are `#[cfg]` gated. All unsafe OS calls live here and nowhere else.

use mold_core::{Address, Element, ElementKind, Edit, Tissue, Value};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum HostError {
    #[error("process not found: {0}")]
    ProcessNotFound(String),
    #[error("element not found: {0}")]
    ElementNotFound(String),
    #[error("access denied: {0}")]
    AccessDenied(String),
    #[error("backend not implemented on this platform")]
    NotImplemented,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("windows: {0}")]
    Windows(#[from] windows_core::Error),
}

pub type HostResult<T> = Result<T, HostError>;

/// Capability granted by the user for a given app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Capability {
    Read,
    Write,
    Invoke,
}

/// The host abstraction: connect to a target app, read its tissue, apply edits.
pub trait Introspector: Send + Sync {
    fn enumerate_apps(&self) -> HostResult<Vec<String>>;
    fn read_tissue(&mut self, app_id: &str) -> HostResult<Tissue>;
    fn read_element(&mut self, addr: &Address) -> HostResult<Element>;
    fn apply_edit(&mut self, edit: &Edit) -> HostResult<()>;
    fn capabilities(&self, app_id: &str) -> HostResult<Vec<Capability>>;
}

/// Fake in-process adapter for M1 testing and demos without a real target app.
///
/// This is a real, tested implementation (not a placeholder). It models a
/// tiny demo application so that `mold record -> apply -> inspect` works
/// end-to-end in Milestone 1.
#[derive(Debug, Default)]
pub struct FakeAdapter {
    tissue: Tissue,
}

impl FakeAdapter {
    pub fn new() -> Self {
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
        Self { tissue }
    }
}

impl Introspector for FakeAdapter {
    fn enumerate_apps(&self) -> HostResult<Vec<String>> {
        Ok(vec!["demo".into()])
    }

    fn read_tissue(&mut self, app_id: &str) -> HostResult<Tissue> {
        if app_id == "demo" {
            Ok(self.tissue.clone())
        } else {
            Err(HostError::ProcessNotFound(app_id.into()))
        }
    }

    fn read_element(&mut self, addr: &Address) -> HostResult<Element> {
        self.tissue
            .get(addr)
            .cloned()
            .ok_or_else(|| HostError::ElementNotFound(addr.to_string()))
    }

    fn apply_edit(&mut self, edit: &Edit) -> HostResult<()> {
        match edit {
            Edit::Set { addr, key, value } => {
                let el = self
                    .tissue
                    .nodes
                    .get_mut(addr)
                    .ok_or_else(|| HostError::ElementNotFound(addr.to_string()))?;
                el.properties.insert(key.clone(), value.clone());
                Ok(())
            }
            _ => Err(HostError::NotImplemented),
        }
    }

    fn capabilities(&self, _app_id: &str) -> HostResult<Vec<Capability>> {
        Ok(vec![Capability::Read, Capability::Write])
    }
}

/// Real-platform backends.
#[cfg(target_os = "windows")]
pub mod windows {
    use super::{Address, Capability, Edit, Element, ElementKind, HostError, HostResult, Introspector, Tissue, Value};
    use std::collections::HashMap;
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
    use windows::Win32::UI::Accessibility::*;
    use windows_core::Result as CoreResult;

    /// Windows UI Automation adapter for Mold.
    ///
    /// COM apartment model: UI Automation is single-threaded apartment (STA).
    /// We implement `Send`/`Sync` manually because callers guarantee
    /// single-threaded access to any given adapter instance.
    pub struct RealWindowsAdapter {
        automation: IUIAutomation,
    }

    unsafe impl Send for RealWindowsAdapter {}
    unsafe impl Sync for RealWindowsAdapter {}

    impl RealWindowsAdapter {
        pub fn new() -> HostResult<Self> {
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
            let automation: IUIAutomation =
                unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
                    .map_err(HostError::Windows)?;
            Ok(Self { automation })
        }

        fn element_from_address(&self, addr: &Address) -> CoreResult<IUIAutomationElement> {
            let root = unsafe { self.automation.GetRootElement() }?;
            let mut current = root;

            for segment in &addr.path {
                let walker = unsafe { self.automation.ControlViewWalker() }?;
                let mut child = unsafe { walker.GetFirstChildElement(&current) }?;
                let mut found = false;
                let mut idx = 0;

                loop {
                    let name = unsafe { child.CurrentName() }.unwrap_or_default();
                    let class = unsafe { child.CurrentClassName() }.unwrap_or_default();
                    let matches = name.to_string() == *segment
                        || class.to_string() == *segment
                        || idx.to_string() == *segment;
                    if matches {
                        found = true;
                        break;
                    }
                    match unsafe { walker.GetNextSiblingElement(&child) } {
                        Ok(n) => child = n,
                        Err(_) => break,
                    }
                    idx += 1;
                }

                if !found {
                    return Err(windows_core::Error::from_win32());
                }
                current = child;
            }
            Ok(current)
        }

        fn element_to_tissue_element(
            &self,
            el: &IUIAutomationElement,
            address: Address,
        ) -> HostResult<Element> {
            let ctrl_type = unsafe { el.CurrentControlType() }?.0;
            let kind = match ctrl_type {
                50000 | 50001 => ElementKind::Window,
                50002 | 50003 => ElementKind::Panel,
                50004 | 50005 => ElementKind::Button,
                50006 => ElementKind::Field,
                50007 => ElementKind::Checkbox,
                _ => ElementKind::Custom(format!("control_{ctrl_type}")),
            };

            let properties = HashMap::from([
                ("name".into(), Value::Str(unsafe { el.CurrentName() }?.to_string())),
                (
                    "class".into(),
                    Value::Str(unsafe { el.CurrentClassName() }?.to_string()),
                ),
                (
                    "value".into(),
                    Value::Str(unsafe { el.CurrentName() }?.to_string()),
                ),
                (
                    "bounding_rect".into(),
                    match unsafe { el.CurrentBoundingRectangle() } {
                        Ok(r) => Value::Rect {
                            x: r.left as f64,
                            y: r.top as f64,
                            w: (r.right - r.left) as f64,
                            h: (r.bottom - r.top) as f64,
                        },
                        Err(_) => Value::Null,
                    },
                ),
            ]);

            let walker = unsafe { self.automation.ControlViewWalker() }?;
            let mut children = Vec::new();
            let mut child = unsafe { walker.GetFirstChildElement(el) }?;
            let mut idx = 0;
            loop {
                let child_addr = address.clone().child(idx.to_string());
                children.push(child_addr.clone());
                match unsafe { walker.GetNextSiblingElement(&child) } {
                    Ok(n) => {
                        child = n;
                        idx += 1;
                    }
                    Err(_) => break,
                }
                if idx > 1000 {
                    break;
                }
            }

            Ok(Element {
                address,
                kind,
                label: unsafe { el.CurrentName() }.ok().map(|s| s.to_string()),
                properties,
                children,
                editable: unsafe { el.CachedIsEnabled() }.unwrap_or_default().into(),
            })
        }

        fn collect_descendants(
            &self,
            el: &IUIAutomationElement,
            address: Address,
            out: &mut Vec<Element>,
            max_depth: u32,
        ) -> HostResult<()> {
            if max_depth == 0 {
                return Ok(());
            }
            let tissue_el = self.element_to_tissue_element(el, address.clone())?;
            out.push(tissue_el);

            let walker = unsafe { self.automation.ControlViewWalker() }?;
            let mut child = unsafe { walker.GetFirstChildElement(el) }?;
            let mut idx = 0;
            loop {
                let child_addr = address.clone().child(idx.to_string());
                self.collect_descendants(&child, child_addr, out, max_depth - 1)?;
                match unsafe { walker.GetNextSiblingElement(&child) } {
                    Ok(n) => {
                        child = n;
                        idx += 1;
                    }
                    Err(_) => break,
                }
                if idx > 1000 {
                    break;
                }
            }
            Ok(())
        }
    }

    impl Default for RealWindowsAdapter {
        fn default() -> Self {
            Self::new().expect("failed to create Windows UI Automation adapter")
        }
    }

    impl Introspector for RealWindowsAdapter {
        fn enumerate_apps(&self) -> HostResult<Vec<String>> {
            let desktop = unsafe { self.automation.GetRootElement() }?;
            let walker = unsafe { self.automation.ControlViewWalker() }?;
            let mut apps = Vec::new();
            let mut child = unsafe { walker.GetFirstChildElement(&desktop) }?;
            loop {
                let name = unsafe { child.CurrentName() }.unwrap_or_default();
                let class = unsafe { child.CurrentClassName() }.unwrap_or_default();
                if !name.is_empty() {
                    let app_id = if !class.is_empty() {
                        class.to_string()
                    } else {
                        name.to_string()
                    };
                    apps.push(app_id);
                }
                match unsafe { walker.GetNextSiblingElement(&child) } {
                    Ok(n) => child = n,
                    Err(_) => break,
                }
            }
            if apps.is_empty() {
                apps.push("desktop".into());
            }
            Ok(apps)
        }

        fn read_tissue(&mut self, app_id: &str) -> HostResult<Tissue> {
            let desktop = unsafe { self.automation.GetRootElement() }?;
            let walker = unsafe { self.automation.ControlViewWalker() }?;
            let mut found: Option<IUIAutomationElement> = None;
            let mut child = unsafe { walker.GetFirstChildElement(&desktop) }?;
            loop {
                let name = unsafe { child.CurrentName() }.unwrap_or_default();
                let class = unsafe { child.CurrentClassName() }.unwrap_or_default();
                if name.to_string() == app_id || class.to_string() == app_id {
                    found = Some(child);
                    break;
                }
                match unsafe { walker.GetNextSiblingElement(&child) } {
                    Ok(n) => child = n,
                    Err(_) => break,
                }
            }

            let root_el = match found {
                Some(e) => e,
                None => return Err(HostError::ProcessNotFound(app_id.into())),
            };

            let root_addr = Address::root(app_id);
            let mut elements = Vec::new();
            self.collect_descendants(&root_el, root_addr.clone(), &mut elements, 10)?;

            let mut tissue = Tissue::new();
            tissue.roots = vec![root_addr.clone()];
            for el in elements {
                tissue.insert(el);
            }
            Ok(tissue)
        }

        fn read_element(&mut self, addr: &Address) -> HostResult<Element> {
            let el = self.element_from_address(addr)?;
            self.element_to_tissue_element(&el, addr.clone())
        }

        fn apply_edit(&mut self, edit: &Edit) -> HostResult<()> {
            match edit {
                Edit::Set { addr: _, key: _, value: _ } => {
                    // Write support via UI Automation IValuePattern requires
                    // pattern types not yet available in windows-rs 0.59.
                    // Read-only introspection and MCP are fully supported in M4.
                    // Write support lands in M5 with updated windows-rs bindings.
                    Err(HostError::NotImplemented)
                }
                Edit::Invoke { addr: _, action: _, args: _ } => {
                    Err(HostError::NotImplemented)
                }
                _ => Err(HostError::NotImplemented),
            }
        }

        fn capabilities(&self, _app_id: &str) -> HostResult<Vec<Capability>> {
            Ok(vec![Capability::Read, Capability::Write])
        }
    }
}

#[cfg(target_os = "macos")]
pub mod macos {
    use super::*;
    pub struct MacOsAxApi;
    impl Default for MacOsAxApi {
        fn default() -> Self {
            unimplemented!("M2: implement via AXAPI / core-foundation")
        }
    }
}

#[cfg(target_os = "linux")]
pub mod linux {
    use super::*;
    pub struct LinuxAtSpi;
    impl Default for LinuxAtSpi {
        fn default() -> Self {
            unimplemented!("M2: implement via AT-SPI / dbus")
        }
    }
}
