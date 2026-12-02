# FireCraft Mobile and Adaptive Workspace

**Status:** Detailed proposal for review; documentation-only planning baseline.  
**Implementation repository:** `aliasfoxkde/FireCraft-CraftAnything-Experiment`  
**Planning branch:** `plan/mobile-adaptive-workspace`  
**Source baseline inspected:** `main` at `01aac06d1112dc284097e25410377ff6cff6eb53`  
**App package:** `0.3.13`, eframe/egui `0.37`  
**Separate host:** `aliasfoxkde/ArtCraft-WebOS`

**Repository scope is explicit:** this project is implemented directly in this repository. The older `aliasfoxkde/FireCraft` repository is a historical/reference donor only. It is not the destination, and no migration into it is part of this plan.

## Product objective

Deliver equal editing capability and quality across desktop, tablet, phone, installed PWA, and WebOS-hosted windows. Device size changes presentation and interaction—not document semantics, command availability, serialization, or the underlying editor.

- **Desktop:** preserve the professional Fireworks-inspired workspace, dockable panels, menus, shortcuts, and precise pointer workflows.
- **Tablet:** provide a distinct adaptive professional workspace, not a scaled phone or compressed desktop.
- **Phone:** canvas-first presentation; hide permanent docks; expose all tools and panels through grouped navigation, contextual sheets, and accessible commands.
- **PWA:** standalone display where supported, flexible orientation, safe-area/keyboard handling, offline app-shell launch, safe updates, and recovery.
- **WebOS:** reuse the same FireCraft editor inside the host viewport. WebOS owns its shell, app lifecycle, Files service, private storage, and permissions.

## Governing design decisions

1. Evolve the existing Rust/egui application in this repository. No second mobile editor, document engine, serializer, or React rewrite.
2. Use the existing **Fit in Window** calculation for first-frame and explicit fit. Measure the actual responsive canvas rectangle first. Do not use static 50% initial zoom or invent a mobile-only fit formula.
3. Never use **Fit Canvas to Contents** for viewport fitting; it modifies document contents/dimensions.
4. Keep viewport/workspace dimensions separate from document dimensions. Rotation, docking, PWA resizing, and device changes must not rotate, crop, or resize existing documents.
5. Phone mode collapses all permanent desktop docks/panel bodies but retains access to every tool, panel, and command.
6. Radial context menu is the default; List remains a complete preference. Both render one shared context-action model.
7. Long-press must be arbitrated before tool mutation so it cannot create brush dots, path nodes, or accidental selections.
8. Canvas-focused/immersive mode captures and restores the exact previous workspace state.
9. PWA orientation remains flexible (`any`); do not force portrait/fullscreen.
10. WebOS source changes remain in the WebOS repository and require a jointly tested, versioned host contract.
11. Platform support claims require workflow evidence on the claimed browser/device—not compilation or screenshots alone.

## Documentation map

| Document | Purpose |
|---|---|
| [Codebase audit](CODEBASE-AUDIT.md) | Current source, observed behavior, gaps, and audit limits |
| [Product specification](PRODUCT-SPEC.md) | Equal-capability requirements, scope, and invariants |
| [Responsive UX](RESPONSIVE-UX.md) | Layout profiles, phone/tablet/desktop behavior, menus and panels |
| [Canvas zoom/presentation](CANVAS-ZOOM-AND-PRESENTATION.md) | Fit behavior, viewport reflow, focus/immersive state |
| [Input/context menu](INPUT-AND-CONTEXT-MENU.md) | Gesture arbitration, multitouch, radial/list actions |
| [Stylus/text input](STYLUS-AND-TEXT-INPUT.md) | Pen metadata, brush sampling, IME/text editing |
| [PWA/WebOS](PWA-AND-WEBOS.md) | Offline lifecycle and separate host integration |
| [Implementation roadmap](IMPLEMENTATION-ROADMAP.md) | Phased implementation and exit criteria |
| [Testing/acceptance](TESTING-AND-ACCEPTANCE.md) | Viewport, browser, physical-device, accessibility and performance evidence |
| [Research references](RESEARCH-REFERENCES.md) | API/spec references and compatibility notes |
| [Task decomposition](TASKS.md) | Proposed work breakdown; root `docs/TASKS.md` is the live ledger |
| [Agent handoff](AGENT-HANDOFF.md) | Correct repository, recovery, audit-first and implementation instructions |

## Current source ownership

This repository's editor and browser client live under `app/`. Key starting points (re-verify paths against current HEAD before editing):

- `app/Cargo.toml`: eframe/egui and browser dependencies.
- `app/src/app.rs`, `app/src/app/`: application state, fit logic, editing operations.
- `app/src/layout.rs`, `app/src/layout/`: workspace composition, chrome and shortcuts.
- `app/src/canvas.rs`: canvas drawing, pointer/tool dispatch, context menu.
- `app/src/menus.rs`: ten top-level menus and menu commands.
- `app/src/panels/`: tools, panel implementations and registry.
- `app/src/dialogs/`: document/file/settings dialogs.
- `app/src/main.rs`, `app/index.html`: native/WASM startup and browser shell.
- `app/src/harness.rs`: headless egui workspace and interaction harness.

Do not create a parallel crate or move this work into the historical repository. Keep WebOS host code in `ArtCraft-WebOS`.

## Scope boundary

The first delivery track is browser/PWA-first adaptive editing. Native Android/iOS applications, a native WebOS shell/ROM, and Linux guest integration are separate follow-on tracks and must not weaken PWA acceptance.

## Status language

- **Observed:** visible in the inspected source/docs.
- **Proposed:** design decision, not yet implemented.
- **Needs verification:** requires local build, browser runtime, or physical device.
- **Blocked:** external hardware, browser behavior, host protocol, or test infrastructure is unavailable.

This package is a plan—not evidence that mobile/tablet/stylus/PWA support is already complete.
