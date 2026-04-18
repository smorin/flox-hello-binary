# PROJECTS.md

Tracking doc for `flox-hello-binary`, the canonical binary-kind
reference extension for [flox](https://github.com/flox/flox).

## Status Legend

- `[x]` Completed
- `[-]` In Progress
- `[ ]` Not Started
- `[~]` Won't fix / Invalid / False positive

## Roadmap at a Glance

| ID  | Title                                    | Version | Status |
|-----|------------------------------------------|---------|--------|
| P01 | Initial macOS release                    | v0.1.0  | `[-]`  |
| P02 | Cross-platform compilation (linux)       | v0.2.0  | `[ ]`  |

---

## [-] Project P01: Initial macOS release (v0.1.0)

**Goal**: Publish a minimal Rust binary extension with macOS
release assets for both architectures so `flox extension install
smorin/flox-hello-binary` works end-to-end on Apple Silicon and
Intel Macs.

**Out of Scope**
- Linux assets (tracked in P02).
- Windows assets (flox's platform matrix doesn't include Windows
  yet; revisit alongside flox core Windows support).
- Checksum enforcement of the downloaded asset (v1 of flox records
  but does not verify; deferred to v3 per the flox roadmap).

### Tests & Tasks

- [x] [P01-T01] Rust crate scaffolding (`Cargo.toml`, `src/main.rs`)
      printing `Hello from $FLOX_EXTENSION_NAME v$FLOX_EXTENSION_VERSION`
      and echoing positional args.
- [x] [P01-T02] `flox-extension.toml` with `asset =
      "flox-hello-binary-{os}-{arch}.tar.gz"`. Template expands to
      `macos-aarch64` / `macos-x86_64` via `std::env::consts`, which
      matches the release asset filenames exactly.
- [x] [P01-T03] `README.md` with install / upgrade / remove
      examples, platform matrix, and a link back to the flox author
      guide.
- [x] [P01-T04] Apache-2.0 `LICENSE` matching flox upstream.
- [x] [P01-T05] `.github/workflows/ci.yml`: `cargo fmt --check`,
      `cargo clippy -- -D warnings`, `cargo test`, and a Python
      `tomllib` parse sanity check on `flox-extension.toml`.
- [x] [P01-T06] `.github/workflows/release.yml`: on `v*` tag push,
      build `x86_64-apple-darwin` on `macos-13` and
      `aarch64-apple-darwin` on `macos-14`, archive each as
      `flox-hello-binary-macos-{arch}.tar.gz`, upload to a GitHub
      release.
- [ ] [P01-T07] Publish the public GitHub repo and push `main`.
- [ ] [P01-T08] Tag and push `v0.1.0`; verify all two macOS assets
      attach to the release.
- [ ] [P01-T09] Apply the `flox-extension` repo topic so
      `flox extension search` surfaces it.

### Deliverable

```sh
$ flox extension install smorin/flox-hello-binary
Resolved hello-binary v0.1.0
Downloading flox-hello-binary-macos-aarch64.tar.gz
Installed flox-hello-binary v0.1.0 (binary)

$ flox hello-binary world
Hello from hello-binary v0.1.0
args: world

```

### Exit Criterion

Repo is public at `github.com/smorin/flox-hello-binary`, tagged
`v0.1.0` with both macOS assets attached, carries the
`flox-extension` topic, and installs cleanly via `flox extension
install smorin/flox-hello-binary` on both Apple Silicon and Intel
Macs.

---

## [ ] Project P02: Cross-platform compilation (v0.2.0)

**Goal**: Extend the release workflow to cover Linux so the
extension installs cleanly outside macOS. Flox itself supports
Linux x86_64 and aarch64 — the reference binary extension should
too.

**Out of Scope**
- Windows targets (blocked on flox core Windows support).
- Static `musl` builds (start with `gnu` for parity with flox's
  own binary releases).

### Tests & Tasks

- [ ] [P02-T01] Add `x86_64-unknown-linux-gnu` matrix leg to
      `.github/workflows/release.yml`, built on `ubuntu-latest`
      natively. Asset name:
      `flox-hello-binary-linux-x86_64.tar.gz`.
- [ ] [P02-T02] Add `aarch64-unknown-linux-gnu` matrix leg via
      [`cross`](https://github.com/cross-rs/cross) on
      `ubuntu-latest` (Docker-backed cross-compile). Asset name:
      `flox-hello-binary-linux-aarch64.tar.gz`.
- [ ] [P02-T03] Verify the `{os}-{arch}` template still matches:
      `std::env::consts::OS` on Linux returns `"linux"`, so the
      existing `flox-extension.toml` template needs no change.
- [ ] [P02-T04] Update `README.md` platform matrix to include the
      two Linux rows.
- [ ] [P02-T05] Tag `v0.2.0`; verify four assets (2 × macOS,
      2 × Linux) attach.
- [ ] [P02-TS01] Example repo CI: add a Linux matrix leg to
      `.github/workflows/ci.yml` so `cargo clippy` / `cargo test`
      run on `ubuntu-latest` in addition to `macos-latest`.
- [ ] [P02-TS02] Manual: install on a Linux x86_64 host and
      confirm `flox hello-binary` runs end-to-end against a GA
      flox binary.

### Exit Criterion

`v0.2.0` release carries four platform assets; `flox extension
install smorin/flox-hello-binary` succeeds on Linux x86_64,
Linux aarch64, macOS x86_64, and macOS aarch64.

---

## Cross-cutting concerns

- **Versioning.** Tags are `vMAJOR.MINOR.PATCH`. Any asset-naming
  change is a MINOR bump so installed-state records stay
  coherent.
- **Asset naming.** Assets MUST match
  `flox-hello-binary-{os}-{arch}.tar.gz` where `{os}` /
  `{arch}` come from `std::env::consts::{OS,ARCH}` on the host
  that runs `flox extension install`. Changing the template
  requires bumping `flox-extension.toml` and a new release tag.
- **Release integrity.** SHA-256 is recorded in flox's state file
  today; v3 of flox will enforce it. Keep release artifacts
  immutable — never overwrite an existing tag's assets.
