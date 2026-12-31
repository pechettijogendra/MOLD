# API Reference

## mold-core

### Tissue
A directed acyclic graph of elements representing a running application's object model.

```rust
pub struct Tissue {
    pub nodes: HashMap<Address, Element>,
    pub roots: Vec<Address>,
}
```

### Address
A globally unique, versioned address of an element inside a running app.

Format: `{app_id}://{path}`

```rust
pub struct Address {
    pub app_id: String,
    pub path: Vec<String>,
    pub generation: u64,
}
```

### Element
One node in the tissue graph.

```rust
pub struct Element {
    pub address: Address,
    pub kind: ElementKind,
    pub label: Option<String>,
    pub properties: HashMap<String, Value>,
    pub children: Vec<Address>,
    pub editable: bool,
}
```

### Edit
An atomic mutation of the tissue / target application.

```rust
pub enum Edit {
    Create { parent: Address, element: Element },
    Set { addr: Address, key: String, value: Value },
    Delete { addr: Address },
    Invoke { addr: Address, action: String, args: Vec<Value> },
    Touch { addr: Address },
}
```

### Recipe
A deterministic, replayable ordered edit log.

```rust
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub target_app: String,
    pub edits: Vec<Edit>,
}
```

### Snapshot
A captured tissue state at a point in time.

```rust
pub struct Snapshot {
    pub id: String,
    pub app_id: String,
    pub captured_at: String,
    pub tissue: Tissue,
}
```

### Key Functions
- `Tissue::topo_order()` — Parents before children
- `Recipe::apply(&mut tissue)` — Apply all edits, returns per-edit results
- `mold_core::diff(left, right)` — Structural diff between two tissues
- `Snapshot::copy_element(src, addr, dst, dst_addr)` — Cross-app element copy

## mold-host

### Introspector Trait
```rust
pub trait Introspector: Send + Sync {
    fn enumerate_apps(&self) -> HostResult<Vec<String>>;
    fn read_tissue(&mut self, app_id: &str) -> HostResult<Tissue>;
    fn read_element(&mut self, addr: &Address) -> HostResult<Element>;
    fn apply_edit(&mut self, edit: &Edit) -> HostResult<()>;
    fn capabilities(&self, app_id: &str) -> HostResult<Vec<Capability>>;
}
```

### Adapters
- `FakeAdapter` — In-process demo app (M1–M6)
- `RealWindowsAdapter` — Windows UI Automation (Windows only)

## mold-mcp

MCP server exposing mold-core as tools:

| Tool | Description |
|------|-------------|
| `mold_list_apps` | List discoverable running applications |
| `mold_inspect` | Read full tissue graph of an app |
| `mold_read` | Read one property of an element |
| `mold_set` | Set one property on an element |
| `mold_apply` | Apply a recipe to the target app |

## mold-plugin-sdk

### Adapter Trait
Every app adapter implements this:

```rust
pub trait Adapter: Send + Sync {
    fn adapter_id(&self) -> &str;
    fn name(&self) -> &str;
    fn capabilities(&self) -> Vec<Capability>;
    fn enumerate_apps(&self) -> AdapterResult<Vec<String>>;
    fn read_tissue(&mut self, app_id: &str) -> AdapterResult<Tissue>;
    fn read_element(&mut self, addr: &Address) -> AdapterResult<Element>;
    fn apply_edit(&mut self, edit: &Edit) -> AdapterResult<()>;
}
```

### PluginFactory (C ABI)
```rust
#[repr(C)]
pub struct PluginFactory {
    pub adapter_id: String,
    pub create: unsafe extern "C" fn() -> *mut std::ffi::c_void,
    pub destroy: unsafe extern "C" fn(*mut std::ffi::c_void),
}
```

Every adapter .dll/.so must export:
```rust
#[no_mangle]
pub extern "C" fn mold_plugin_factory() -> PluginFactory { ... }
```

## mold-cli

```
mold list                           # List discoverable apps
mold inspect <app>                  # Print tissue as JSON
mold read <app> <addr> <key>        # Read one property
mold set <app> <addr> <key> <value> # Set one property
mold apply <recipe.json>            # Apply a recipe
mold record <app> --out file.json   # Record a recipe
mold agent --goal "..." --app demo  # AI agent (offline)
mold snapshot <app> --out file.json # Capture tissue snapshot
mold diff <left.json> <right.json>  # Diff two snapshots
mold capability <app>               # Show capability policy
mold mcp                            # Start MCP server
```

## Data Formats

| Format | Extension | Use |
|--------|-----------|-----|
| Tissue | `.tissue.json` | Serialized tissue graph |
| Recipe | `.recipe.json` | Ordered edit log |
| Snapshot | `.snap.json` | Tissue state at point in time |
| Manifest | `plugin-manifest.json` | Plugin metadata |
| Capability | `capability.toml` | Sandbox policy |

## Error Handling

All public APIs return `Result<T, HostError>` or `Result<T, AdapterError>`:

```rust
pub enum HostError {
    ProcessNotFound(String),
    ElementNotFound(String),
    AccessDenied(String),
    NotImplemented,
    Io(std::io::Error),
    Windows(windows_core::Error),
}
```

## Security

- All edits require a matching capability in the user's capability TOML
- Read-only introspection is the default (never mutates)
- API keys never stored by Mold (user brings their own)
- Unsafe OS calls isolated in `mold-host` only
