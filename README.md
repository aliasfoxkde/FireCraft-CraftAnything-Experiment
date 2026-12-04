# FireCraft

**FireCraft - Open Source Raster and Vector Graphics Editor.** A clean-room, modern reimagining of
Adobe Fireworks CS6, built in Rust with egui/eframe. It combines raster and vector editing, web
graphics, animation states, live effects, MCP automation, and a portable desktop workflow.

> FireCraft is not affiliated with Adobe. It contains no Adobe code.

## Project direction (2026-12-04)

This repository is the **current FireCraft working repository** for the owner-directed polish and cleanup pass. After that work is accepted, the intended product destination is the existing [aliasfoxkde/FireCraft repository](https://github.com/aliasfoxkde/FireCraft). That migration has not happened yet. Continue normal development here until a reviewed migration plan is approved and the destination is verified.

The two repositories must not be overwritten or merged wholesale. Preserve their histories, tags, releases, unique code, documentation, issues and deployment configuration until a source/destination audit establishes the correct transition method and rollback. The migration planning history in [PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md](docs/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md) and [LEGACY-FIRECRAFT-MIGRATION-REGISTER.md](docs/LEGACY-FIRECRAFT-MIGRATION-REGISTER.md) contains an earlier direction and is explicitly superseded by the owner decision recorded on 2026-12-04.

FireCraft remains a focused, modern Fireworks CS6-style raster/vector/web-graphics editor. Broader publishing, professional prepress, RAW photo, advanced motion/video and all-in-one studio ideas are recorded as future **DesignCraft** candidates, not commitments to expand FireCraft. See [DesignCraft future scope](docs/planning/designcraft-future-scope.md), the [software reference catalog](docs/research/graphics-software-reference-catalog.md), and the [feature extraction matrix](docs/research/feature-extraction-matrix.md).

## Download and try FireCraft

- **[Download the latest release — FireCraft v0.3.11](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.11)**
  for Windows, macOS, Linux, and WebAssembly. Linux packages include AppImage, DEB, and Flatpak.
- **[Open the v0.3.11 Web app on GitHub Pages](https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/)**;
  check the served `BUILD-INFO.txt` for its exact source revision.
- **[Browse the hosted documentation site](https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/documentation/)** for a searchable guide index, tutorials, feature references, roadmap, and engineering notes.
- **[Open the Cloudflare review preview — v0.3.11](https://wasm-review-v0-3-11.firecraft-web.pages.dev/)**.
  Check the served build marker for its exact source; the production marketing site remains a
  separate deployment.
- Explore the companion [ArtCraft WebOS demo](https://artcraft-webos.pages.dev/) or browse the
  [documentation and tutorials](docs/README.md).

## Documentation

The [hosted documentation site](https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/documentation/)
provides searchable navigation, featured guides, article reading, and links to the GitHub Wiki. The
[repository documentation map](docs/README.md) lists the source pages and groups them by purpose.

- **Product and releases:** [roadmap](docs/PRODUCT_ROADMAP.md), [changelog](.github/CHANGELOG.md),
  and [Windows 11 review checklist](docs/testing/windows-11-review-v0.3.11.md).
- **Learn:** [tutorials](docs/tutorials/README.md) and [keybindings](docs/tutorials/keybindings.md).
- **Feature guides:** [feature inventory](docs/features/README.md), [infinite canvas](docs/features/infinite-canvas.md),
  [Find & Replace](docs/features/find-replace.md), and [file browser](docs/features/file-browser.md).
- **Develop:** [architecture](docs/architecture.md), [build and release](docs/build-release.md),
  [contribution guide](.github/CONTRIBUTING.md), and [agent instructions](AGENTS.md).
- **Planning and evidence:** [active tasks](docs/TASKS.md), [current audit](docs/AUDIT-2026-11-28.md),
  and [workflow documentation plan](docs/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md).

## What is in the box

- **CS6-style workspace**: 10 menus, tool palette, dual dock, collapsible/floating/snapping panel
  groups, multi-document tabs, Original/Preview/2-Up/4-Up, full-screen canvas.
- **36 tools**, including oval marquee, freeform vector paths, Replace Color, and Red Eye Removal.
- **God-view infinite canvas** that extends the page background, reveals off-page objects, and
  ghosts hidden layers while keeping flat exports page-bounded.
- **Find & Replace** for text/names **and colors** (fills, strokes, gradient stops, live-effect
  colors), with live match counts and Find Next.
- **Layered `.fw.png`** round-trip: normal PNG plus embedded project data for pages, layers,
  symbols, styles, and out-of-page objects.
- **Real Intelligence panel** using any OpenAI-compatible endpoint; it reports setup/errors instead
  of inventing output.
- **MCP JSON-RPC 2.0 server** and headless CLI (`info`, `export`, `convert`, `batch`, `apply`,
  `list-commands`).
- **In-app file browser** with editable address bar, compact type filters, and smooth dragging.
- **Windows integration**: AppUserModelID and best-effort Jump List for recent documents and tasks.

## Quick start

```sh
cd app
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release -- --demo
```

Windows release build:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The release profile uses LTO, one codegen unit, aborting panics, and stripped symbols. See
[Build & Release](docs/build-release.md) for the distribution layout and why FireCraft ships one
portable executable rather than a directory of DLLs.

## CLI examples

```sh
firecraft info --demo
firecraft export --demo showcase.svg
firecraft batch ./assets --format webp --out ./dist
firecraft list-commands
firecraft mcp --demo
```

## License

FireCraft is released under the [MIT License](LICENSE). It is a clean-room project and is not
affiliated with Adobe; see the trademark note at the end of the license.

## Repository conventions

- Domain vocabulary: [GLOSSARY.md](docs/GLOSSARY.md)
- Architecture decisions: [docs/adr/](docs/adr/)
- Reference research: [docs/research/](docs/research/)
- Agent guidance: [AGENTS.md](AGENTS.md) and [CLAUDE.md](CLAUDE.md)
- Do not commit build artifacts.
- Keep modules and docs focused; split by user goal before a file becomes a monolith.
