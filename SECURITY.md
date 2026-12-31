# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.0   | ✅        |
| < 0.1.0 | ❌        |

## Reporting a Vulnerability

**Do not open public GitHub issues for security vulnerabilities.**

Please email security@mold.run with:
- A description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)

We will:
1. Acknowledge receipt within 48 hours
2. Provide a status update within 7 days
3. Coordinate disclosure timeline with you
4. Credit you in the release notes (if desired)

## Scope

In scope:
- `mold-core` — tissue graph, edits, recipes
- `mold-host` — OS introspection (Windows UI Automation)
- `mold-mcp` — MCP server over stdio
- `mold-cli` — command-line interface
- `mold-agent` — AI agent planning
- `mold-plugin-sdk` / `mold-plugin-loader` — adapter plugins

Out of scope:
- Third-party adapter crates (`mold-adapter-*`)
- Target applications being inspected/edited
- User's AI provider API keys (user brings their own)

## Security Model

### Capability Sandbox
Mold uses a capability-based sandbox. No edit runs without a matching entry in the user's `capability.toml`. Users are prompted on first use of any new capability (same model as Craft Anything).

### Read-Only Default
Studying an app (`mold inspect`, `mold read`) never mutates the target application. Write operations (`mold set`, `mold apply`) require explicit `Write` capability.

### OS-Level Isolation
All unsafe OS calls are isolated in `mold-host`. The `Introspector` trait boundary ensures no OS-specific code leaks into `mold-core`.

### No Credential Handling
Mold never sees, stores, or transmits AI API keys, OAuth tokens, or application credentials. Users sign into their own agents and applications.

### Supply Chain
- `cargo-deny` (`deny.toml`) blocks unknown/crate license issues
- Dependabot monitors for vulnerable dependencies
- MSRV pinned to Rust 1.89+
- All crates dual-licensed MIT OR Apache-2.0

## Vulnerability Disclosure Timeline

| Stage | Target |
|-------|--------|
| Acknowledgement | 48 hours |
| Initial assessment | 7 days |
| Fix developed | 30 days |
| Public disclosure | After fix released (90 days max) |

## Security Contacts

- Email: security@mold.run
- PGP: https://mold.run/security.asc
- GitHub: https://github.com/mold-run/mold/security/advisories

## Acknowledgments

We thank security researchers who responsibly disclose vulnerabilities. Names will be listed in our hall of fame (pending consent).
