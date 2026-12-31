# Risk Assessment

This document identifies the main technical risks for Mold and how we mitigate or accept them.

## Risk Matrix

| Risk | Likelihood | Impact | Severity | Mitigation |
|------|-----------|--------|----------|------------|
| Accessibility API fragility | High | High | 🔴 Critical | Abstract behind `Introspector` trait; per-platform adapters; version-pinned adapters; graceful degradation |
| App updates break adapters | High | Medium | 🟡 High | SemVer-compatible adapter releases; adapter auto-update; fallback to FakeAdapter |
| Deterministic replay fails for network/timer apps | Medium | High | 🟡 High | Document limitation; record+replay works for UI/dom mutations; network-dependent edits marked non-deterministic |
| Local AI quality trails cloud | Medium | Medium | 🟡 Medium | MockAgent works offline; RemoteAgent option for cloud models; user chooses |
| OS-level introspection security review | Medium | High | 🟡 High | Capability sandbox; read-only default; no credential handling; security audit before v1.0 |
| WASI plugin sandbox escape | Low | High | 🟡 Medium | libloading with symbol validation; capability gating; run plugins in separate process (planned) |
| Binary supply chain compromise | Low | High | 🟡 Medium | cargo-deny; Dependabot; pinned MSRV; reproducible builds (planned) |
| Recipe format instability | Medium | Medium | 🟡 Medium | SemVer on recipe format; migration tool (planned); versioned recipes |
| Cross-app copy semantic mismatch | Medium | Medium | 🟢 Low | Best-effort copy with warnings; user confirmation for destructive ops |
| Agent hallucination (wrong edits) | Medium | Medium | 🟢 Low | Dry-run mode; user approval before applying; recipe diff review |
| Performance regression on large tissues | Low | Medium | 🟢 Low | criterion benchmarks in CI; regression alerts; O(n) algorithms |

## Top 3 Risks — Detailed

### 1. Accessibility API Fragility (🔴 Critical)

**Problem:** Windows UI Automation, macOS AXAPI, and Linux AT-SPI are incomplete, private, or change between OS updates. An adapter that works today may break tomorrow.

**Mitigation:**
- `mold-host::Introspector` trait abstracts all OS calls
- Per-platform adapter crates (`mold-adapter-windows`, `mold-adapter-macos`, `mold-adapter-linux`)
- Adapter versioning pinned to OS version
- `FakeAdapter` fallback for testing/demos
- Graceful degradation: read-only mode if write unsupported

**Acceptance:** This is inherent to the problem space. No existing solution (Craft Anything, Forma, computer-use agents) avoids this entirely.

### 2. App Updates Break Adapters (🟡 High)

**Problem:** Target apps (Figma, PowerPoint, Blender) update frequently, changing their accessibility trees.

**Mitigation:**
- Adapters are separate crates with independent release cycles
- Users can pin adapter versions
- Auto-update checks adapter compatibility on Mold startup
- Community-driven adapter ecosystem shares maintenance burden

### 3. OS-Level Introspection Security Review (🟡 High)

**Problem:** Reaching into another process's memory/UI tree raises security review concerns on macOS (entitlements), Windows (admin/UAC), and Linux (permissions).

**Mitigation:**
- Read-only introspection by default
- User prompted on first write capability (like Craft Anything)
- No credential handling; user signs into their own apps
- Security audit before v1.0
- SECURITY.md disclosure process

## Risks Accepted (No Mitigation Possible)

| Risk | Reason Accepted |
|------|----------------|
| Deterministic replay fails for network-dependent apps | Fundamental limitation; network state cannot be captured deterministically |
| Local AI model quality vs cloud | User can choose RemoteAgent; local-first is a core value |
| Adapter maintenance burden | Community ecosystem model; no way to avoid without per-app APIs |

## Risk Monitoring

- CI runs `cargo bench` on every PR; regression >10% fails the build
- Dependabot alerts reviewed weekly
- Security advisories monitored via GitHub
- Community adapters reviewed before being listed in official registry

## Emergency Response

If a critical vulnerability is found in OS introspection:
1. Disable write capabilities by default
2. Release patch within 72 hours
3. Notify all adapter authors
4. Publish post-mortem within 14 days
