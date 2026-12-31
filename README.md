# MOLD — Running Software as a Live Material

Mold lets AI agents inspect, reshape, and compose **already-running applications** — without rebuilding them.

## What Mold Does

| Instead of… | Mold does… |
|-------------|------------|
| Generating replacement apps | Reshaping running apps live |
| Clicking pixels (computer-use agents) | Reading and mutating actual object trees |
| Per-app APIs (Figma API, Blender bpy) | Cross-app structured composition via OS accessibility |
| Cloud-only agents | Local-first AI with optional remote LLM |

## Quick Start

```powershell
# Build
cargo build --release

# List discoverable apps
./target/release/mold list

# Inspect an app's object tree
./target/release/mold inspect demo

# AI agent edits an app (offline)
./target/release/mold agent --goal "make the frame red" --app demo

# Record and replay a recipe
./target/release/mold record demo --out recipe.json
./target/release/mold apply recipe.json
```

## Project Structure

| Crate | Purpose |
|-------|---------|
| `mold-core` | Tissue graph, edits, recipes, snapshots, diff |
| `mold-host` | OS introspection (FakeAdapter + RealWindowsAdapter) |
| `mold-mcp` | MCP server via rmcp |
| `mold-agent` | Offline MockAgent + AgentRunner |
| `mold-cli` | CLI: list, inspect, read, set, apply, record, agent, snapshot, diff, capability, mcp |
| `mold-gui` | eframe/egui spatial workspace GUI |

## License

Dual-licensed under **MIT OR Apache-2.0**.

## Repository

https://github.com/pechettijogendra/MOLD