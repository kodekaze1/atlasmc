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

Nothing yet.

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
