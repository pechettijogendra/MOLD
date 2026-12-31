# Contributing to Mold

Thank you for wanting to contribute to Mold! Mold is a new approach to building,
controlling, and interacting with running software. Every contributor helps shape
this new paradigm.

## How to Contribute

### 1. File an Issue First
Before writing code, open an issue to discuss your idea. This helps us align on
direction and avoid duplicate work.

Issue templates:
- **Bug Report** — something is broken
- **Feature Request** — new capability for Mold core
- **Adapter Request** — request a new app adapter (Figma, Blender, PowerPoint, etc.)
- **Security** — security vulnerability (private)

### 2. Fork & Clone
```powershell
git clone https://github.com/mold-run/mold.git
cd mold
```

### 3. Make Changes
- Follow Rust conventions: `cargo fmt`, `cargo clippy -D warnings`
- All tests must pass: `cargo test --all-targets`
- Add unit tests for new logic in `crates/*/src/lib.rs`
- Update `README.md` if user-facing behavior changes

### 4. Submit a Pull Request
- Push to your fork and open a PR against `main`
- Describe what changed and why
- Link to the issue you're resolving
- Include a screenshot or GIF if UI-related

## Adapter Contributions (M5+)

Mold's power comes from community adapters. To add support for a new app:

1. Create a new crate: `crates/mold-adapter-<appname>/`
2. Implement the `Adapter` trait from `mold-plugin-sdk`
3. Export `mold_plugin_factory()` as `#[no_mangle] pub extern "C" fn`
4. Set `crate-type = ["cdylib"]` in Cargo.toml
5. Add a `plugin-manifest.json` with app name, version, capabilities
6. Submit a PR with the adapter and a demo GIF

Example adapter: `crates/mold-adapter-demo/`

## Code of Conduct

- Be respectful and inclusive
- No harassment or discrimination
- Accept constructive criticism gracefully
- Focus on what's best for the project and its users

## License

Mold is dual-licensed under MIT OR Apache-2.0. By contributing, you agree to
license your contributions under the same terms.

## Questions?

- Open a GitHub Discussion
- Join our Discord: discord.gg/mold-run
- Email: maintainers@mold.run
