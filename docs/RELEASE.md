# Release Strategy

## Versioning

Mold follows [Semantic Versioning](https://semver.org/) (SemVer).

| Version | Meaning |
|---------|---------|
| `0.1.0` | Initial public release (M6) — core engine, agent, plugin SDK |
| `0.2.0` | Real Windows write support (M5.5) |
| `0.4.0` | Plugin marketplace + community adapters |
| `1.0.0` | Stable recipe format, capability sandbox, production-ready |

## Release Channels

| Channel | Content | Cadence |
|---------|---------|---------|
| `stable` | Tested, signed installers | Monthly |
| `beta` | Release candidates | Weekly |
| `nightly` | Unstable, from `main` | Every commit |

## Distribution

| Platform | Format | Signing |
|----------|--------|---------|
| Windows | MSI + portable ZIP | Code-signed (EV cert) |
| macOS | DMG + CLI zip | Notarized + signed |
| Linux | AppImage + deb + rpm | GPG-signed |
| FreeBSD | tar.gz | GPG-signed |
| Web | WASM viewer zip | Subresource Integrity |

## Release Process

1. **Feature freeze** — No new features, only bug fixes
2. **Release candidate** — Tag `vX.Y.0-rc.1`, run full test matrix
3. **Stable release** — Tag `vX.Y.0`, build all platforms, create GitHub Release
4. **Announcement** — Blog post, Discord, Twitter/X, Hacker News
5. **Post-release** — Monitor issues, patch releases as needed

## Artifacts per Release

- `mold-<ver>-windows-aarch64.zip` (portable CLI)
- `mold-<ver>-windows-x64.msi` (installer)
- `mold-<ver>-macos-aarch64.dmg`
- `mold-<ver>-macos-x86_64.dmg`
- `mold-<ver>-linux-x86_64.AppImage`
- `mold-<ver>-linux-x86_64.deb`
- `mold-<ver>-linux-x86_64.rpm`
- `mold-<ver>-freebsd-x86_64.tar.gz`
- `mold-<ver>-web.zip` (WASM viewer)
- `SHA256SUMS.txt` with checksums for every file

## Auto-Update

- **AppImage**: `.zsync` files for AppImageUpdate
- **macOS**: Sparkle-style updates
- **Windows**: MSI updates via GitHub Releases API
- **CLI**: `mold update` command (planned M6.5)

## Cadence

| Release Type | Frequency | Criteria |
|--------------|-----------|----------|
| Patch (`0.1.x`) | As needed | Bug fixes, security patches |
| Minor (`0.x.0`) | Monthly | New features, adapter support |
| Major (`x.0.0`) | As needed | Breaking changes, stable recipe format |
