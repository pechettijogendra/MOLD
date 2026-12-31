# Architecture Diagram

```mermaid
flowchart TD
    %% AI Agent Layer
    A[AI Agent<br/>MockAgent / Remote LLM]
    
    %% CLI Interface
    CLI[mold CLI<br/>list, inspect, agent, snapshot, diff, capability]
    
    %% MCP Server
    MCP[mold-mcp<br/>rmcp server over stdio]
    
    %% Core
    CORE[mold-core<br/>tissue graph, edits, recipes, snapshots, diff]
    
    %% Host
    HOST[mold-host<br/>Introspector trait<br/>FakeAdapter / RealWindowsAdapter]
    
    %% Plugin System
    SDK[mold-plugin-sdk<br/>Adapter trait, PluginManifest, PluginFactory]
    LOADER[mold-plugin-loader<br/>libloading .dll/.so hot-loading]
    ADAPTER[mold-adapter-demo<br/>example adapter cdylib]
    
    %% Target Apps
    TARGET[Running Applications<br/>Figma, Blender, PowerPoint,<br/>browser, desktop apps]
    
    %% Connections
    A <-->|MCP| MCP
    CLI <--> CORE
    MCP <--> CORE
    CORE <--> HOST
    HOST <-->|OS APIs| TARGET
    SDK <--> LOADER
    LOADER <--> ADAPTER
    ADAPTER <-->|app-specific| TARGET
    
    %% Styling
    classDef agent fill:#e1f5fe,stroke:#01579b,stroke-width:2px
    classDef core fill:#fff3e0,stroke:#e65100,stroke-width:2px
    classDef host fill:#f3e5f5,stroke:#4a148c,stroke-width:2px
    classDef plugin fill:#e8f5e9,stroke:#1b5e20,stroke-width:2px
    classDef target fill:#ffebee,stroke:#b71c1c,stroke-width:2px
    
    class A agent
    class CORE core
    class HOST host
    class SDK,LOADER,ADAPTER plugin
    class TARGET target
```

## Architecture Layers

| Layer | Responsibility | Crates |
|-------|---------------|--------|
| **AI Agent** | Plans edits from natural-language goals | `mold-agent` |
| **CLI / MCP** | User and AI-client interface | `mold-cli`, `mold-mcp` |
| **Core** | Tissue graph, edits, recipes, snapshots, diff | `mold-core` |
| **Host** | OS-level introspection (UI Automation, AXAPI, AT-SPI) | `mold-host` |
| **Plugin SDK** | `Adapter` trait, manifest format, C ABI factory | `mold-plugin-sdk` |
| **Plugin Loader** | Dynamic .dll/.so loading via `libloading` | `mold-plugin-loader` |
| **Adapters** | Per-app implementations (Figma, Blender, etc.) | `mold-adapter-*` |
| **Target Apps** | Running native applications being inspected/edited | — |

## Data Flow

1. User types a goal into `mold agent --goal "..."`
2. `MockAgent` plans edits based on the current tissue graph
3. `AgentRunner` executes edits through `mold-host::Introspector`
4. `RealWindowsAdapter` (or FakeAdapter) applies edits via UI Automation
5. Every mutation is recorded as a `Recipe` for reproducible replay
6. `mold snapshot` + `mold diff` capture and compare tissue states
7. `mold mcp` exposes all capabilities to external AI clients via stdio
