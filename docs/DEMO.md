# 30-Second Demo Concept

## Goal
Make developers instantly understand Mold's unique capability: **reshaping already-running software live, with an AI agent, recorded as a reproducible recipe.**

## The Demo (30 seconds)

### 0–5s: Setup
**Visual**: `mold gui` opens (or CLI). Two tiles appear side by side:
- Left: A running design tool (Figma) with a blue frame
- Right: A running slide deck (PowerPoint) with an empty slide

**Audio**: "Mold lets you reshape software that's already running."

### 5–15s: The Agent Command
**Visual**: User types in the agent panel: *"Duplicate this frame, set fill to brand red, copy into slide 2 of the deck."*

The agent (MockAgent, running locally) plans the edits:
1. Read frame properties from Figma
2. Set fill color to red
3. Copy element to PowerPoint slide 2

**Visual**: Changes appear **live** in both windows simultaneously. The Figma frame turns red. The PowerPoint slide gets a new red frame.

**Audio**: "No screenshots. No pixel-clicking. Direct, structured edits to the running apps."

### 15–25s: The Recipe
**Visual**: `mold apply recipe.json` runs on a **second, clean machine**. The same edits reproduce automatically — Figma frame turns red, PowerPoint slide gets the frame.

**Text overlay**: "Running software as a live material. Deterministic. Replayable."

### 25–30s: The Reveal
**Visual**: Mold logo appears with tagline.

**Text**: "Mold — Running software as a live material. Open source. Rust-native. MCP-first."

**Audio**: "Mold. Reshape running software, live."

## What Makes This Demo Work

| Element | Why It Matters |
|---------|---------------|
| **Live edits** | Shows Mold touches running apps, not static files |
| **Two apps** | Proves cross-app composition (Figma → PowerPoint) |
| **Recipe replay** | Proves determinism and reproducibility |
| **Offline agent** | No API keys, no cloud, runs locally |
| **30 seconds** | Short enough to hold attention, long enough to prove capability |

## Recording Instructions

1. Set up two VMs or windows side by side
2. Record screen at 1080p, 30fps
3. Add subtle cursor highlight
4. Add text overlays in post (not burned into video)
5. Keep under 30 seconds — trim ruthlessly
6. Export as MP4, H.264, under 50MB

## Where to Use
- GitHub repository banner
- Product Hunt launch
- Twitter/X announcement
- Hacker News "Show HN"
- Discord/Reddit communities
