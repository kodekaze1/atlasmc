# Contributing to Atlasmc

Thanks for your interest in contributing. Atlasmc is a fork of
[Arnis](https://github.com/louis-e/arnis) by Louis Erbkamm, licensed
under Apache 2.0. Contributions to either project are independent —
contributing to Atlasmc does not enroll you in upstream Arnis or vice
versa.

## Development setup

You need:

- **Rust stable** (1.95 or newer). Install via [rustup](https://rustup.rs).
- **Windows**: Visual Studio 2022 Build Tools with the "Desktop development
  with C++" workload (provides `link.exe`).
- **Linux**: GTK 3 + WebKitGTK 4.1 + libsoup 3 development headers. On
  Ubuntu/Debian:
  ```
  sudo apt install libgtk-3-dev build-essential pkg-config \
                   libglib2.0-dev libsoup-3.0-dev libwebkit2gtk-4.1-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).

Optional: [Nix](https://nixos.org/) — a `flake.nix` is committed.

## Common workflows

```sh
# Run the GUI
cargo run

# Run the CLI (no GUI features)
cargo run --no-default-features -- --terrain --path=/path/to/world --bbox="lat,lng,lat,lng"

# Run tests
cargo test --all-targets --all-features

# Lint and format
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings

# Audit dependencies
cargo install cargo-audit
cargo audit
```

CI runs the lint, build, and test commands above on every PR; passing
locally is the easiest way to avoid back-and-forth.

## OneDrive note (Windows)

If your clone lives inside a OneDrive-synced folder, OneDrive may lock
files mid-build and corrupt the `target/` directory. Atlasmc ships a
`.cargo/config.toml` that pins `target-dir` to a path outside OneDrive
(`%USERPROFILE%/.cargo/target/atlasmc`). Adjust the path or remove the
file if your machine doesn't sync to OneDrive.

## Pull requests

- Branch from `main`. Keep PRs scoped to one logical change where
  possible.
- Run `cargo fmt` and `cargo clippy --all-targets --all-features
  -- -D warnings` before opening the PR. CI will fail otherwise.
- Add or update tests when behavior changes.
- Reference the issue your PR addresses, if any.
- Apache 2.0 is "inbound = outbound": by submitting code you agree to
  license your contribution under Apache 2.0. No CLA required.

## Commit style

Imperative mood, present tense. Wrap the body at ~72 columns.

```
Component: short summary in the imperative

Longer body explaining why, not what (the diff shows what). Include
links to upstream issues, relevant Arnis commits, or external context.

Co-Authored-By: collaborators (when applicable)
```

## Reporting bugs

Use [GitHub Issues](https://github.com/kodekaze1/atlasmc/issues) with the
"Bug report" template. Please include:

- Atlasmc version (from the GUI footer or `cargo run -- --version`).
- Operating system and version.
- The bbox you tried (very useful for reproducing).
- Any error output, ideally with the log file from
  `%LOCALAPPDATA%\com.atlasmc.app\logs\` (Windows) or the equivalent
  on macOS / Linux.

## Reporting security issues

See [SECURITY.md](SECURITY.md). Don't open a public issue for security
vulnerabilities — use a private Security Advisory.

## Code of Conduct

By participating you agree to abide by the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Attribution

The bulk of the codebase is upstream Arnis by Louis Erbkamm and 53+
contributors. The fork's modifications are listed in
[NOTICE](NOTICE). When discussing the codebase, please credit upstream
where appropriate.
