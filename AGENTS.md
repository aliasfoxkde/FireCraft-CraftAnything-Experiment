# Repository Agent Guide

## Instruction precedence

This file is the provider-neutral repository baseline. Read it together with
[CLAUDE.md](CLAUDE.md), which supplies FireCraft-specific invariants and commands.
When both cover a topic, follow the stricter applicable rule; project-specific behavior
in `CLAUDE.md` is authoritative for FireCraft implementation details.

## Repository facts

- **Current working repository:** `aliasfoxkde/FireCraft-CraftAnything-Experiment` is the active location for the owner-directed FireCraft polish and cleanup pass.
- **Intended product destination:** the existing `aliasfoxkde/FireCraft` repository is the planned destination after polish and cleanup are accepted. The migration has not happened yet; do not modify its main branch, rewrite its history, or assume it is a donor-only repository unless a specific task authorizes that work.
- **Direction and migration authorities:** the owner decision recorded on 2026-12-04 supersedes the earlier experiment-first destination decision in [experiment-first consolidation plan](docs/planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md) and [legacy migration register](docs/history/LEGACY-FIRECRAFT-MIGRATION-REGISTER.md). Use [DesignCraft future scope](docs/planning/designcraft-future-scope.md) to understand the intended FireCraft product boundary.
- FireCraft is a clean-room Rust/egui raster and vector graphics editor focused on the modern Fireworks CS6 workflow. Keep advanced DTP/prepress, RAW/photo development, general-purpose motion/video and broad all-in-one design-suite ideas in the separately scoped DesignCraft research unless the owner explicitly changes the product boundary.
- Do not create a permanent DesignCraft branch or speculative runtime scaffolding. Use short-lived research/technical-spike branches only when explicitly tasked.
- The application crate and Cargo commands live in `app/`.
- Active work and checkboxes belong in [`docs/TASKS.md`](docs/TASKS.md); measured state belongs in [`docs/audits/`](docs/audits/); architecture belongs in [`docs/architecture.md`](docs/architecture.md) and [`docs/adr/`](docs/adr/).
- Keep the user-facing product roadmap in [`docs/planning/PRODUCT_ROADMAP.md`](docs/planning/PRODUCT_ROADMAP.md).
- Use [`docs/README.md`](docs/README.md) as the documentation map; preserve the directory layout:
  project/architecture/usage material in `docs/`, GitHub community health files and the generated
  changelog in `.github/`.
- GitHub contribution entry points live in `.github/CONTRIBUTING.md`, `.github/SECURITY.md`,
  `.github/CODE_OF_CONDUCT.md`, `.github/ISSUE_TEMPLATE/`, `.github/PULL_REQUEST_TEMPLATE.md`, and
  `.github/CODEOWNERS`.
- Do not copy Adobe code, artwork, proprietary assets, or third-party project code into this
  clean-room repository. Record third-party assets and their licenses in
  [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

## Working rules

1. Inspect `git status`, the current branch, and relevant task/ADR docs before editing. Preserve
   all pre-existing and concurrent changes; do not reset, clean, or overwrite another worker's
   edits.
2. Use the repository's graph route for symbol/relationship questions when the graph server is
   available. Use `rg`/`rg --files` for docs, literals, configuration, or gaps in graph results.
3. Make changes at the narrowest behavioral seam. Preserve document, undo, export, accessibility,
   and platform invariants. Record a new ADR when a material architectural decision changes.
4. Do not introduce placeholders, stub implementations, simulated integrations, or fabricated
   results. In plans, label examples as examples and distinguish planned work from implemented work.
5. Add or update behavior tests when the user asks for verification or when the change requires
   regression coverage. Run formatting, lint, tests, and target checks appropriate to the change;
   report exact commands and any host/platform limitations.
6. Update the active task ledger and affected user/developer documentation in the same change.
   Keep historical audit snapshots dated; do not rewrite old measurements as current.
7. Do not claim coverage, WCAG conformance, format parity, platform support, release readiness, or
   successful deployment without current machine-readable or reproducible evidence. Define the
   measurement and record the tool, command, source revision, and result.
8. Keep CI fail-closed for release gates. Pin actions/dependencies where the project's policy
   requires it; validate artifact identity, checksums, platform matrix, and release metadata before
   publication.
9. Commit and push only when the user explicitly asks. A request to build or audit does not by
   itself authorize publishing binaries or deploying a public site.
10. Tie UI validation and docs to the same reproducible workflow. Before claiming an interface behavior
    works, record the scenario, build/version, platform, and evidence. A static screenshot proves
    appearance only, not interaction. Follow the [documentation and workflow evidence process](docs/planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md)
    when changing UI behavior, tutorials, screenshots, or release docs.

## Finish each task with

- A concise summary of code, docs, tests, and artifacts changed.
- Exact verification results and known gaps.
- Updated task status and a concrete next action for anything still open.
