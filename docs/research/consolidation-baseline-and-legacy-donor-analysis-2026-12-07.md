# FireCraft Consolidation Baseline and Legacy Donor Analysis

> **Prepared:** 2026-12-07  
> **Target repository:** \`aliasfoxkde/FireCraft-CraftAnything-Experiment\`  
> **Target baseline:** \`main\` at \`323c0609140fe666d7b97591635d621c39aeb184\`  
> **Donor repository:** \`aliasfoxkde/FireCraft\`  
> **Donor baseline inspected:** \`main\` at \`8ea41ee651f0d778a087dff47e8ecf89e84ee10f\`  
> **Purpose:** establish the factual basis for [the consolidated-app implementation plan](../planning/CONSOLIDATED-APP-IMPLEMENTATION-PLAN-2026-12.md).  
> **Evidence rule:** this is a GitHub source/configuration review, not a local build or hands-on acceptance report. Any fact requiring local worktree state, installed applications, or interactive OS testing remains unverified until an agent records it.

## 1. Executive assessment

The target repository is the correct place to consolidate FireCraft. Its operating instructions and prior repository-reset plan explicitly designate it as the canonical product repository and designate \`aliasfoxkde/FireCraft\` as a legacy donor/reference repository. The direction is therefore not to merge the old repository into the new one, nor to import its workspace wholesale. It is to keep the target's Rust/egui app as the only product implementation and selectively port proven behavior, test vectors, format support, and design knowledge from the donor.

The target is a coherent single-application Rust project with existing boundaries for file operations, canvas, layout, panels, menus, persistence, document state, codecs, MCP/CLI and the Windows shell. It has a useful headless UI harness, integration tests, a module-size guard, security/dependency tooling, a documented architecture, and a canonical task ledger. These are real assets to retain.

It is not yet a polished, low-debt architecture. The biggest remaining risks are:

1. **Document-format compatibility:** the target's layered \`.fw.png\` is a standard PNG carrying a FireCraft-specific versioned JSON payload in an \`iTXt\` chunk. The donor has a dedicated Fireworks PNG implementation using native \`mkTS\`/\`mkBT\` structures, tile payloads and unknown-node preservation. These are not interchangeable formats and self-round-trip tests cannot prove Fireworks compatibility.
2. **State integrity:** the target stores the active document both in \`FireCraft.doc\` and in \`open_docs[active_doc]\`, with a synchronization invariant. Undo/redo are represented on the app state. This deserves a deliberate per-document session/state review before making architectural changes.
3. **Large application modules:** the target's \`app.rs\` remains approximately 6,745 lines; \`canvas.rs\` approximately 3,434; \`layout.rs\` approximately 2,535; \`panels/bodies.rs\` approximately 1,945; \`formats.rs\` approximately 1,598; \`panels/mod.rs\` approximately 1,475; and \`menus.rs\` approximately 1,328. These figures are source-file line counts observed on the inspected baseline, not complexity metrics. They identify review and change-risk hotspots, not automatic extraction requirements.
4. **Model/UI coupling:** \`app/src/doc.rs\` imports egui types such as \`Color32\` and \`Vec2\`. This makes the serialized document model dependent on its presentation framework.
5. **Mutation and history invariants:** app methods are the intended command seam, but the existing code and audits call for further proof that panels, menus, shortcuts, file workflows, CLI and MCP apply edits consistently with undo, dirty tracking, cache invalidation and persistence.
6. **Persistence resilience:** native JSON snapshots and browser \`localStorage\` snapshots have a 4.5 MB document threshold; oversized snapshots deliberately omit documents. Snapshot version is currently 1. The save/restore contract needs explicit migrations, backup/recovery and quota/error behavior rather than silent fallback.
7. **Release and support evidence:** a successful compile or CI job does not prove a native install/edit/save/export workflow on every OS. Platform support, native file operations, browser storage, clipboard and release artifacts need exact-SHA receipts.

The recommended target is a **modular monolith**: one application, one document model, one authoritative per-document editing/session model, one file-format boundary, one command/mutation path, and isolated platform adapters. Introduce a separate library crate only when a measured boundary offers independent testing or reuse without creating duplicate types, parallel state, or build/release complexity.

## 2. Repositories and source-of-truth policy

| Concern | Canonical target | Legacy donor |
|---|---|---|
| Repository | [FireCraft-CraftAnything-Experiment](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment) | [FireCraft](https://github.com/aliasfoxkde/FireCraft) |
| Role | Sole active product and development history | Historical implementation, feature, issue and research source |
| Branch used for this plan | \`plan/consolidated-app-implementation-2026-12\` | No donor branch is modified |
| Baseline reviewed | [\`323c0609\`](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/commit/323c0609140fe666d7b97591635d621c39aeb184) | [\`8ea41ee6\`](https://github.com/aliasfoxkde/FireCraft/commit/8ea41ee651f0d778a087dff47e8ecf89e84ee10f) |
| Product task ledger | \`docs/TASKS.md\` | Historical issue/task records only |
| Architecture authority | \`docs/architecture.md\` and \`docs/adr/\` | Reference material; not binding on target architecture |
| Migration authority | \`docs/planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md\` and \`docs/history/LEGACY-FIRECRAFT-MIGRATION-REGISTER.md\` | Source of donor evidence and crosswalk |

The target's \`AGENTS.md\` and \`CLAUDE.md\` explicitly prohibit merging the donor's unrelated Git history or treating its \`main\` as the destination. Preserve that rule. The donor repository and its releases should remain intact until every useful capability, issue, PR, branch, sample and provenance record has an intentional disposition.

The donor's branches and PRs are historical work, not pre-approved implementation candidates. In particular, older \`feat/experiment-merge\` and \`feat/post-mvp-execution\` branches are diverged from current donor \`main\`; their work must be reviewed by commit and behavior, not merged as a batch.

## 3. Target repository baseline

### 3.1 Product topology

The target is one Rust 2024 \`app/\` application using egui/eframe 0.37 and a single native/WASM implementation. The application is organized as a Rust application rather than a web application rewritten in JavaScript. WebAssembly provides a browser build of the Rust app; HTML/JS/CSS in the web host are deployment/bootstrap/bridge surfaces, not a second editor implementation.

There is no reason to introduce the donor's 15-crate engine workspace into the target merely to make the architecture look more layered. The target has intentionally retained one application crate and has already extracted useful behavior seams. Crate extraction should require a written rationale, a dependency graph, an independent test boundary, a measured build or maintenance benefit, and proof that the old owner no longer contains a second implementation.

### 3.2 Main source hotspots

| File | Approximate lines | Initial review focus |
|---|---:|---|
| \`app/src/app.rs\` | 6,745 | State ownership, gesture routing, per-tab lifecycle, mutation/undo seams |
| \`app/src/canvas.rs\` | 3,434 | Pointer routing, rendering/hit testing, clipping, coordinate transforms, performance |
| \`app/src/layout.rs\` | 2,535 | Top-level composition, docks, shortcuts, responsive workspace, focus |
| \`app/src/panels/bodies.rs\` | 1,945 | Panel writes, state ownership, repeated widget logic |
| \`app/src/formats.rs\` | 1,598 | File format dispatch, serialization, codec isolation, error paths |
| \`app/src/doc.rs\` | 1,619 | Document schema, serialization compatibility, egui coupling |
| \`app/src/panels/mod.rs\` | 1,475 | Registry, dock interactions, geometry, panel lifecycle |
| \`app/src/menus.rs\` | 1,328 | Menu dispatch, duplicate commands, shortcut mapping |
| \`app/src/mcp.rs\` | 891 | Transport parsing and shared command execution |
| \`app/src/persistence.rs\` | 459 | Snapshot schema, atomic saves, browser quota, recovery |

These counts are dated evidence from the inspected tree and must be regenerated by the implementation agent on its actual checkout before refactoring. Existing module boundaries have already reduced several modules from earlier sizes; do not re-create old extraction work or split a file just to meet a line-count threshold.

### 3.3 Existing architecture worth retaining

- \`app/files.rs\` owns file/session intents and exposes a \`FileService\` seam so tests can inject file behavior.
- \`app/arrange.rs\`, \`app/edit.rs\`, and \`app/object.rs\` own extracted command families.
- \`layout/chrome.rs\`, panel bodies/registry, and pure panel geometry provide existing composition boundaries.
- \`harness.rs\` boots the real egui UI headlessly at representative sizes and allows interaction/state assertions.
- CLI and MCP are exposed in the same application rather than being separate products.
- \`persistence.rs\` separates native config-directory snapshots from WASM browser storage.
- \`docs/architecture.md\` documents the important behavioral invariants, including active-document synchronization, page-bounded export despite god-view editing, focus-sensitive shortcuts, and dialog/app-method ownership.
- The repository has phase-based tasks, dated audits, progress receipts, ADRs, format/behavior tests, CI, CodeQL, coverage ratchets, dependency policy and packaging scripts.

Retain these unless evidence shows a better option. Improvements should deepen the existing seams rather than create wrapper modules that merely forward every call.

## 4. Legacy donor findings

The donor repository has a very different, broader 15-crate Rust workspace. Its valuable contribution is not an alternate UI to ship. It is a source of tested domain behavior, file-format knowledge, codecs, geometry/rendering algorithms, fuzz cases, scripting semantics and parity evidence.

| Donor area | Potential value | Default disposition |
|---|---|---|
| \`crates/fwpng\`, \`crates/doc\` | Native Fireworks PNG chunk/node reader and writer; \`mkTS\`, \`mkBT\`, tile references, unknown-node preservation | Highest-priority compatibility research; adapter or behavioral port after external corpus proof |
| \`crates/io\` | Additional codec and interchange behavior, including PSD and other formats | Compare per format; port only a demonstrated capability gap |
| \`crates/engine\` | Typed command catalog, session/history/journal, inverse deltas and transaction ideas | Compare semantics; retain target command and state model unless an ADR proves a migration is better |
| \`crates/compose\`, \`crates/filters\`, \`crates/raster\` | Compositing, effects, mask/raster algorithms | Port algorithms or test vectors behind target model seams after visual and performance validation |
| \`crates/vector\`, \`crates/geom\`, \`crates/text\`, \`crates/color\` | Geometry, path, boolean, typography and color behavior | Port domain behavior or pure algorithms where the target has a verified gap |
| \`crates/scripting\`, \`crates/app-cli\` | ExtendScript compatibility and automation breadth | Future compatibility layer; require sandbox, parity and API design |
| \`crates/webexport\`, \`web/\` | HTML/CSS/slice export and WebOS bridge ideas | Port acceptance cases or contract details only when relevant |
| Donor docs, tests, corpus and ADRs | Feature definitions, corner cases, test vectors and historic rationale | Reference and crosswalk; do not adopt claims without re-verification |

### 4.1 A key distinction: target layered PNG versus Fireworks PNG

The target's \`.fw.png\` save path currently encodes the target's \`Document\` as JSON and embeds it in a FireCraft-keyed \`iTXt\` chunk in an otherwise page-bounded PNG. This preserves FireCraft's own editable document representation. It is not, by itself, proof that Fireworks CS6 can read that payload or that FireCraft can read arbitrary native Fireworks files.

The donor's \`fwpng\` implementation models native Fireworks chunk/node structures such as \`mkTS\` and \`mkBT\`, tiled bitmap data and unknown nodes. This is materially different. The implementation must define an explicit import/export compatibility boundary. It must not simply replace the target document model with the donor's model.

The PNG Third Edition specification matters here: PNG chunk type flags carry critical/ancillary and safe-to-copy semantics; editors must preserve unknown ancillary chunks when the relevant safe-to-copy rules permit, preserve ordering constraints, validate chunk lengths and CRCs, and handle \`iTXt\` UTF-8/compression fields correctly. Unknown chunk bytes cannot be blindly reordered or discarded. See the W3C PNG specification, especially chunk naming, iTXt, CRC, chunk ordering and PNG editor conformance:
- https://www.w3.org/TR/2025/REC-png-3-20250624/
- https://www.w3.org/TR/png/

A format adapter should retain opaque source data where semantic decoding is not implemented and should make loss explicit. It must not silently drop unsupported content during a save.

### 4.2 Provenance and licensing gate

The target is MIT-licensed. The donor's root workspace packages declare Apache-2.0, while the donor's nested standalone \`app/\` package declares MIT; the top-level donor repository also carries a separate license file. Those labels are not sufficient to decide whether a specific file, asset, algorithm or dependency can be copied. Every candidate import needs file-level provenance and applicable license review.

The donor's \`app/MECHANICS.md\` states that information was extracted from the original \`Fireworks.exe\` using Ghidra decompiler output. The donor's \`AGENTS.md\` also contains a clean-room rule prohibiting decompilation. This inconsistency is a provenance concern requiring investigation and, where necessary, legal review. It does not by itself prove that code was copied or establish a legal conclusion. Do not port donor source, Adobe-derived artifacts, reverse-engineered code or assets into the target until provenance is resolved and approved. Prefer behavioral reimplementation and independent test vectors.

## 5. High-priority target risks requiring proof

| ID | Risk | Why it matters | Required proof |
|---|---|---|---|
| R-01 | Native \`.fw.png\` compatibility is not established by FireCraft's iTXt self-round-trip | External Fireworks files may contain native chunk trees, bitmap tiles, metadata and unsupported content | Independently sourced sample corpus, structural inspection, pixel render, edit/save/reopen, unknown chunk retention |
| R-02 | Active document duplicated between \`doc\` and \`open_docs[active_doc]\` | Any missed synchronization can save, undo or edit stale state | Per-tab session model and invariant tests across open/switch/save/close/undo/redo |
| R-03 | Undo/redo scope may not align with document tabs | A history action can target the wrong document or leak operations between tabs | Per-document history tests and multi-tab end-to-end workflows |
| R-04 | Document types depend on egui types | UI framework upgrades or alternative surfaces can leak into file schema and domain logic | Neutral domain types with explicit, tested presentation conversion |
| R-05 | Persistence uses a version-1 snapshot and fixed browser size threshold | Quota errors, stale schemas or oversized docs can lose expected recoverability | Versioned migrations, backup/recovery, quota tests, atomic native writes and visible outcome |
| R-06 | Direct UI mutation could bypass command/undo/dirty/cache rules | User operations become non-repeatable and may not survive save/reopen | Audit every write path and enforce one mutation policy |
| R-07 | Format support labels may overstate actual capability | A visible option can imply read/write support when implementation is partial or absent | Generated capability matrix with read/write/partial/unsupported and real evidence |
| R-08 | Oversized modules and public mutable state | Feature changes can create accidental cross-subsystem coupling | Narrow owned state objects, focused modules and measurable dependency direction |
| R-09 | Platform behavior may be assumed from compilation | File pickers, clipboard, windows, storage, keyboard and canvas differ | Native OS and current-browser workflow receipts on exact release bytes |
| R-10 | Donor source provenance is inconsistent | Importing code may violate target license or clean-room commitments | File-level source map and owner/legal disposition before source reuse |

## 6. Evidence, metrics and limits

The baseline metrics in this report are file/path observations, not an objective quality score. Do not convert line counts into a project health percentage. Regenerate source inventory, module sizes, dependency graph, cargo feature graph, file-format capability table and tests on the branch before changing code.

The GitHub Actions history observed during this review showed successful main-branch CI/coverage/CodeQL runs on recent commits, with the most recent visible full CI run not necessarily at the same SHA as the latest source checkout. The current baseline must be re-run on the branch's exact parent/source SHA. No new local build or interactive GUI execution was performed as part of this report.

Local machine details unavailable through the GitHub review—uncommitted changes, stashes, alternate worktrees, agent sessions, locally installed dependencies and external test files—must be inventoried by the agent before any refactor or donor migration. Never infer an empty working tree from a clean GitHub branch.

## 7. Research references

1. **W3C, Portable Network Graphics (PNG) Specification, Third Edition (2025).** Normative chunk structure, CRC, iTXt encoding/compression, unknown chunk semantics, safe-to-copy behavior, ordering and PNG editor conformance. https://www.w3.org/TR/2025/REC-png-3-20250624/
2. **Microsoft Azure Architecture Center, Strangler Fig pattern.** Incremental migration, routing, coexistence and anti-corruption adapters; useful as a migration principle, not as an instruction to keep two editor products active. https://learn.microsoft.com/en-us/azure/architecture/patterns/strangler-fig
3. **Cargo workspaces.** Workspace membership, shared dependency resolution and lockfile behavior. Use only if a new library boundary is justified; do not introduce a workspace just to mimic the donor. https://doc.rust-lang.org/cargo/reference/workspaces.html
4. **Cargo resolver and feature unification.** Dependency features are unified by resolution; optional dependencies and target features need deliberate design. https://doc.rust-lang.org/cargo/reference/resolver.html and https://doc.rust-lang.org/cargo/reference/features.html
5. **Cargo manifest package metadata.** The \`license\` field is SPDX metadata; a package's declared license is not a substitute for file-level provenance. https://doc.rust-lang.org/cargo/reference/manifest.html
6. **egui/eframe.** Native and WebAssembly support share the same Rust UI framework, but backend constraints and platform acceptance still differ. https://github.com/emilk/egui
7. **egui_kittest.** Headless widget interaction, accessibility-tree queries and snapshot testing. Use for targeted UI behavior tests; retain model/command tests and real browser/native acceptance. https://github.com/emilk/egui/tree/main/crates/egui_kittest
8. **egui accessibility guide.** Labels, descriptions, roles, AccessKit tree, and keyboard semantics. https://github.com/emilk/egui/blob/main/docs/accessibility.md
9. **cargo-deny.** Dependency advisory, license, source and ban policy checks. https://github.com/EmbarkStudios/cargo-deny

