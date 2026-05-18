# Changelog

All notable changes to Atlasmc are documented in this file. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
this project adheres to [Semantic Versioning](https://semver.org/).

The fork's version line is aligned with upstream
[Arnis](https://github.com/louis-e/arnis) — the major and minor
components track upstream's version when this fork was created from it,
and the patch component tracks fork-specific revisions. So `2.7.1` =
"based on upstream `2.7.0`, plus Atlasmc revisions". When upstream
ships a new version, we may sync and rebase to align again.

## [Unreleased]

### Added

- **Server-bundle export**: new `--server-bundle` CLI flag. After
  generating a Java world, also produces a `<world_dir>_server.zip`
  containing the world plus a starter `server.properties`, `eula.txt`,
  and a README explaining how to drop it next to a Paper/Spigot/vanilla
  server jar and run. Implementation in `src/server_bundle.rs`. The
  `zip` crate is no longer gated behind the `bedrock` feature so
  server-bundle works on `--no-default-features` builds too.

### Changed

- **README rebuild plan**: explicit completion state per step. Steps 1,
  2, 3 (visual refresh), 5, 8, 9 marked complete. Step 4 (workspace
  split) marked deferred. Native `.litematic` export removed from
  Step 5's scope (Litematica imports `.schem` natively, so the
  engineering cost isn't worth it).

## [2.7.2] — 2026-04-27

### Added

- **Sponge Schematic export**: new `--schem` CLI flag and
  `WorldFormat::SpongeSchematic` enum variant. Produces a gzipped
  Sponge Schematic v2 `.schem` file readable by WorldEdit,
  FastAsyncWorldEdit, and Litematica's importer. Blocks-only for v1
  (no block entities, entities, biomes, or block-state properties);
  CLI-only for v1 (the GUI Java/Bedrock toggle is unchanged).
  Implementation lives in `src/world_editor/schematic.rs`.
- **Pluggable Overpass mirrors**: new `--overpass-url <URL>` CLI flag
  (repeatable) overrides the default public-mirror primary list. The
  fallback list still kicks in if every supplied URL fails. Useful
  for self-hosted Overpass instances and paid proxies.
- `CONTRIBUTING.md`, `SECURITY.md`, and `CHANGELOG.md` for project
  hygiene.

### Changed

- **Visual refresh of the desktop GUI**: aesthetic alignment with the
  marketing site at atlasmc-web-opal.vercel.app. Atlasmc green (oklch
  0.74 0.18 145) replaces the inherited Arnis amber; dark blue-grey
  background; Pixelify Sans wordmark logo replaces louis-e's PNG;
  refined buttons, inputs, modal, settings rows, progress bar, search
  box. All JS class hooks and Tauri command surface preserved.
- `CODE_OF_CONDUCT.md` enforcement contact email changed from upstream
  Arnis's `info@louisdev.de` to the Atlasmc maintainer's email plus
  the GitHub Security Advisory channel.

### Removed

- Self-signed Windows code-signing pipeline. Self-signed binaries get
  the same SmartScreen treatment as unsigned ones, so the pipeline
  added complexity without helping users. A real Authenticode cert
  upgrade can be wired in here when one is available.

## [2.7.1] — 2026-04-27

First release under the Atlasmc brand. Forked from upstream Arnis
v2.7.0 ([louis-e/arnis @ 2d0a0aa](https://github.com/louis-e/arnis/commit/2d0a0aa)).

### Added

- `NOTICE` file at the repo root listing upstream attribution, the full
  list of fork modifications (per Apache 2.0 §4(b)), and the
  third-party data sources used by the application.
- `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md` for project hygiene.
- `.github/workflows/audit.yml` — `rustsec/audit-check` runs on every
  push to `main`, on `Cargo.{toml,lock}` changes in PRs, and weekly on
  Sundays.
- `.cargo/config.toml` — pins `target-dir` to `%USERPROFILE%/.cargo/target/atlasmc`
  to dodge OneDrive corruption when the maintainer's clone lives inside
  a OneDrive-synced folder. CI overrides via `CARGO_TARGET_DIR=target`.

### Changed

- Renamed package, binary, Tauri bundle identifier, Linux desktop
  entry, GUI window title, and 18 user-facing locales from "Arnis" to
  "Atlasmc".
- Generated Minecraft world folders are now named "Atlasmc World N" /
  "Atlasmc {area}.mcworld" (was "Arnis World N" / "Arnis {area}.mcworld").
  The Java auto-rename check in `src/gui.rs` was updated to match the
  new prefix.
- Replaced upstream display strings in the bundled datapack and behavior
  pack manifests, the `taginfo.json` project descriptor, the GitHub
  release workflow name, the bug-report issue template, and the Linux
  `.desktop` file.
- Bumped to `softprops/action-gh-release@v2` defaults; release pipeline
  triggered by tag push on `v*` instead of manual release creation.
- Replaced upstream Arnis's GitHub Sponsor button (`buy_me_a_coffee:
  louisdev`) with a placeholder template; removed in-app links to
  upstream's Discord and Buy Me a Coffee.
- Reframed `README.md` and the in-app license screen with attribution
  to upstream Arnis instead of "download only from arnismc.com" copy.

### Removed

- Upstream telemetry endpoint (`https://arnismc.com/telemetry/...`).
  `TELEMETRY_URL` is now empty so the fork cannot transmit any data
  to upstream's infrastructure even if a user enables the consent flag.
- Upstream update-check endpoint
  (`https://raw.githubusercontent.com/louis-e/arnis/main/Cargo.toml`).
  `REMOTE_CARGO_TOML_URL` is now empty; the existing failure handler
  treats this as "no update available".
- Upstream private Overpass mirror (`api.arnismc.com`) from the request
  plan in `src/retrieve_data.rs` — the fork no longer consumes
  upstream's bandwidth.
- "Arnis/" identifier and "+https://github.com/louis-e/arnis" URL from
  User-Agent strings sent to AWS Terrain Tiles, IGN France, IGN España,
  GSI Japan, and Overture Maps.
- Self-signed Windows code-signing pipeline. Self-signed certs don't
  help users (Defender flags them the same as unsigned), so we'll wait
  for a real certificate before re-adding signing.
- Orphan upstream-branded image assets (`assets/git/{banner,bbox-finder,
  documentation,gui,preview,recognition}.{png,jpg}`, `cli.gif`,
  `src/gui/images/buymeacoffee.png`, `src/gui/images/discord.png`).

### Fixed

- The release workflow no longer fails on the Windows runner due to a
  malformed `Locate signtool.exe` step (em-dash encoded as UTF-8 broke
  PowerShell's parser when the file was read as CP1252).
