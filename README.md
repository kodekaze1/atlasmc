# Atlasmc

> Generate real-world locations in Minecraft Java Edition (1.17+) and Bedrock Edition.

**Atlasmc is a fork of [Arnis](https://github.com/louis-e/arnis) by [Louis Erbkamm](https://github.com/louis-e), licensed under Apache-2.0. See [NOTICE](NOTICE) for attribution and a list of modifications.**

Atlasmc creates Minecraft worlds that reflect real-world geography, topography, and architecture by processing OpenStreetMap[^1] data alongside multi-source elevation tiles (AWS Terrain Tiles, USGS 3DEP, IGN France, IGN España, GSI Japan) and ESA WorldCover satellite land-cover data.

## Status

This fork is in early rebrand and is not yet packaged for release. The codebase compiles and runs from source; pre-built binaries, an installer, signed releases, and a hosted web generator are pending the items in [the rebuild plan](#rebuild-plan).

## Usage

Open the app, choose your area on the map using the rectangle tool, select your Minecraft world (Java) or output folder (Bedrock), then click **Start Generation**. Settings cover world scale, spawn point, building interior generation, terrain-only mode, build-height extension via a bundled datapack/behavior pack, map rotation, and more.

For Bedrock output, a `.mcworld` file is written to your Desktop and can be imported into Minecraft Bedrock on Windows, iOS, Android, or Minecraft Education.

## Building from source

Prerequisites:

- [Rust](https://rustup.rs) stable (1.95 or newer).
- On Windows: Visual Studio 2022 Build Tools with the "Desktop development with C++" workload (provides `link.exe`).
- On Linux: GTK and WebKitGTK development packages (`gtk3`, `pango`, `glib`, `webkit2gtk-4.1`, `libsoup-3`); see `flake.nix` for the full Nix-based setup.

Build commands:

```sh
# GUI build (default — Tauri desktop app)
cargo run

# CLI build (no GUI dependencies)
cargo run --no-default-features -- --terrain --path="C:/YOUR_PATH/.minecraft/saves/worldname" --bbox="min_lat,min_lng,max_lat,max_lng"
```

Nix users can run directly from the flake (once the fork is published to a Git host):

```sh
nix run github:YOUR_REMOTE/atlasmc -- --terrain --path=YOUR_PATH/.minecraft/saves/worldname --bbox="min_lat,min_lng,max_lat,max_lng"
```

## Project objectives

- **Modularity** — keep data fetching, processing, and world generation in distinct modules.
- **Performance** — fast generation across large bounding boxes.
- **Documentation** — clear in-code documentation and an external docs site (pending).
- **User experience** — approachable for end users; CLI for advanced workflows.
- **Cross-platform** — Windows, macOS, and Linux.

## Rebuild plan

Atlasmc's rebrand and modernization is tracked as a nine-step plan:

1. **Rename and identity** — rebrand the package, binary, Tauri identifier, and Linux desktop entry; remove upstream-only network endpoints. *(complete)*
2. **License and attribution** — bundled `NOTICE` file, fork-aware GUI license screen, and this README. *(complete)*
3. **Frontend modernization** — visual refresh of the GUI to match the marketing site; build tooling rewrite deferred. *(complete — visual refresh)*
4. **Cargo workspace split** — split into `core`, `elevation`, `world-java`, `world-bedrock`, `cli`, and `gui` crates. *(deferred)*
5. **Pluggable integrations** — pluggable Overpass mirrors via `--overpass-url`, pluggable elevation providers (already abstracted), `WorldFormat` enum for output formats, `.schem` Sponge Schematic export via `--schem`, and a multiplayer-server bundle export via `--server-bundle`. Native `.litematic` is intentionally skipped — Litematica's importer reads `.schem` files, so the engineering cost of a separate format isn't worth it. *(complete)*
6. **Feature expansion** — plugin API for custom OSM element processors, headless server mode with a REST/WebSocket API, hosted web generator, biome/season variants.
7. **Funding** — GitHub Sponsors, Open Collective, Polar.sh, optional paid hosted tier. No token deployment.
8. **CI/CD parity** — Windows/Linux/macOS-universal Tauri builds via GitHub Actions, SBOM generation, `cargo audit` and `cargo deny`, signed releases. *(complete — release pipeline + audit; SBOM and real signing pending)*
9. **Docs site** — Astro/Next.js-based replacement for the upstream `arnismc.com`. *(complete — initial)*

## Contributing

The fork is in flux during the rebrand; contribution guidelines and a `CONTRIBUTING.md` will follow once Step 4 (workspace split) lands. In the meantime, feel free to open issues for bugs you hit on top of upstream Arnis 2.7.0.

## Acknowledgements

Atlasmc builds on the work of the upstream [Arnis](https://github.com/louis-e/arnis) project by Louis Erbkamm and its 53+ contributors. The original Arnis project has been recognized in academic and press publications:

- [Building realistic Minecraft worlds with Open Data on AWS: How Arnis uses elevation datasets at scale](https://aws.amazon.com/de/blogs/publicsector/building-realistic-minecraft-worlds-with-open-data-on-aws-how-arnis-uses-elevation-datasets-at-scale/)
- [Floodcraft: Game-based Interactive Learning Environment using Minecraft for Flood Mitigation and Preparedness for K-12 Education](https://www.researchgate.net/publication/384644535_Floodcraft_Game-based_Interactive_Learning_Environment_using_Minecraft_for_Flood_Mitigation_and_Preparedness_for_K-12_Education)
- [Hackaday: Bringing OpenStreetMap Data into Minecraft](https://hackaday.com/2024/12/30/bringing-openstreetmap-data-into-minecraft/)
- [TomsHardware: Minecraft Tool Lets You Create Scale Replicas of Real-World Locations](https://www.tomshardware.com/video-games/pc-gaming/minecraft-tool-lets-you-create-scale-replicas-of-real-world-locations-arnis-uses-geospatial-data-from-openstreetmap-to-generate-minecraft-maps)
- [XDA Developers: Hometown Minecraft Map: Arnis](https://www.xda-developers.com/hometown-minecraft-map-arnis/)

The original Arnis logo is by [@nxfx21](https://github.com/nxfx21).

## License

Copyright (c) 2022-2026 Louis Erbkamm (louis-e), and the Atlasmc contributors from 2026 onward.

Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at <http://www.apache.org/licenses/LICENSE-2.0>.

Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See [LICENSE](LICENSE) for the full license text and [NOTICE](NOTICE) for attribution and the list of fork modifications.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.

[^1]: <https://en.wikipedia.org/wiki/OpenStreetMap>
