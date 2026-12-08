# Phase 55 — Consolidated application, technical-debt reduction and legacy donor integration

> **Program plan:** [Consolidated App Implementation Plan](../planning/CONSOLIDATED-APP-IMPLEMENTATION-PLAN-2026-12.md)  
> **Evidence baseline:** [Consolidation Baseline and Legacy Donor Analysis](../research/consolidation-baseline-and-legacy-donor-analysis-2026-12-07.md)  
> **Agent handoff:** [Consolidation Agent Handoff](../history/CONSOLIDATION-AGENT-HANDOFF-2026-12-07.md)  
> **Cross-repository authority:** [Phase 33 — Experiment-first reset and legacy migration](phase-33-experiment-first-repository-reset-and-legacy-migration.md) and [Legacy Migration Register](../history/LEGACY-FIRECRAFT-MIGRATION-REGISTER.md)  
> **Status:** proposed; no implementation task is complete by virtue of appearing here.

Phase 55 deepens the existing Phase 33 migration program into dependency-ordered engineering tasks. \`docs/TASKS.md\` remains the only active task index. This file owns the Phase 55 task checkboxes; do not create another competing backlog.

## Gate 0 — Preserve and measure before changing

- [ ] **55.1 — Local-state and ownership inventory.** Inspect the actual checkout, branch, remotes, staged/unstaged/untracked/ignored changes, stashes, local commits, worktrees, active agent sessions and current PRs. Record owner and exact SHA for every active item. Do not reset, clean, stash, overwrite, delete or prune anything. **Proof:** dated inventory and cleanly attributable ownership map.
- [ ] **55.2 — Reproduce the baseline gates.** On the exact canonical baseline, run all available target commands from \`app/\`: format, strict Clippy, tests, WASM compile, coverage, audit/deny, docs checks and performance smoke; capture exact versions, toolchain, output and limitations. Reconcile with hosted CI for the same SHA. **Proof:** baseline receipt with pass/fail/blocked/unverified split.
- [ ] **55.3 — Generate source, test and dependency inventories.** Count Rust files/lines, tests, test fixtures, modules, largest files, Cargo direct/transitive dependencies, target-specific features and public mutable state. Map production/test ownership and all existing module-size suppressions. **Proof:** machine-readable inventory plus human summary.
- [ ] **55.4 — Trace the critical user workflows.** Map source and test paths for new/open/save/save-as/save-all/close, multiple tabs, selection, undo/redo, autosave/recovery, vector edit, raster edit, export, CLI, MCP and browser host. Mark actual behavior versus documentation claim. **Proof:** source-backed workflow matrix.
- [ ] **55.5 — Reconcile existing work and tasks.** Refresh Phase 33, Phase 38, Phase 54 and relevant existing issue/PR states against current source. Do not duplicate a task already being worked or mark an old task complete without exact evidence. **Proof:** updated status/discrepancy report.

**Gate 0 acceptance:** the real local state is preserved; a reproducible baseline exists; the next work item has a single owner and a bounded scope.

## Gate 1 — Architecture and provenance decisions

- [ ] **55.6 — Define the target ownership map.** Document domain document, per-tab session, workspace UI, application coordinator, mutation service, renderer, format service, platform adapters and automation adapters. Map existing structs/modules and identify ownership overlaps. **Proof:** updated architecture proposal with before/after dependency diagram.
- [ ] **55.7 — Decide document/session ownership.** Trace \`FireCraft.doc\`, \`open_docs[active_doc]\`, selection, history, dirty and tab identity. Propose one authoritative representation and migration plan; retain compatibility until tests cover all tab operations. **Proof:** ADR plus failing-before tests for stale-tab/history defects.
- [ ] **55.8 — Decide mutation/undo semantics.** Inventory every production write path in canvas, panels, menus, shortcuts, dialogs, CLI, MCP and browser host. Define atomic apply, transaction/group, undo, dirty, cache and failure behavior. Do not import a donor registry without a concrete need. **Proof:** mutation-path matrix and ADR.
- [ ] **55.9 — Decide format boundary and target schema policy.** Compare target FireCraft iTXt format and donor native Fireworks chunk/node model. Define import/export boundaries, opaque data retention, unsupported content policy, format versioning and rollback. **Proof:** format ADR with explicit non-goals and migration policy.
- [ ] **55.10 — Review donor provenance and licenses.** Audit exact candidate files, commit history, dependency and asset licenses, donor package metadata and the decompiler-related documentation inconsistency. Record what can be used as behavior reference, what can be ported, what requires owner/legal review and what is prohibited. **Proof:** file-level provenance register and owner decision; no source imported before approval.

**Gate 1 acceptance:** target architecture is explicit; no second application/model/command system is planned; provenance decisions are visible and unresolved risks block source reuse.

## Gate 2 — External file-format compatibility foundation

- [ ] **55.11 — Build the independent sample corpus.** Collect or identify legally usable, independently created Fireworks PNG files spanning vector, raster, text, layers, pages/states, symbols, effects, metadata, tile-heavy documents and unsupported constructs. Hash each source and record origin/permission. **Proof:** corpus manifest with expected behavior and no private/proprietary samples lacking approval.
- [ ] **55.12 — Map native chunk structures.** Inspect donor \`fwpng\` reader/writer, tests and the exact donor SHA for \`mkTS\`, \`mkBT\`, tile banks/references, node trees, ordering and unknown-node rules. Correlate structures to corpus observations. **Proof:** format field map with evidence and uncertainty.
- [ ] **55.13 — Implement/verify bounded PNG chunk parsing.** Add byte-level tests for signature, lengths, offsets, CRC, iTXt fields/UTF-8/compression, ordering, limits and malformed/truncated input. Follow PNG critical/ancillary and safe-to-copy rules. **Proof:** deterministic parser suite and fuzz seed coverage.
- [ ] **55.14 — Preserve opaque/unknown data safely.** Design storage and copy policy for unknown ancillary chunks/nodes, including safe-to-copy and ordering constraints. Ensure edits to known data do not silently discard unsupported structures. **Proof:** byte-preservation and ordering regression fixtures.
- [ ] **55.15 — Preserve target-format backward compatibility.** Test all existing target layered iTXt files; add version detection and explicit migration/defaulting for future schema changes. Do not change current file layout without compatibility tests. **Proof:** old-target-format corpus passes read/edit/save/reopen.
- [ ] **55.16 — Implement native Fireworks import adapter.** Use target-owned domain types and a narrow format adapter. Preserve opaque data and report unsupported features honestly. Keep target serialization independent of donor model types. **Proof:** external corpus open/render tests and structural parse tests.
- [ ] **55.17 — Prove save/reopen/interchange semantics.** Test open, render, edit, save, reopen, export and unsupported-content warnings. Compare rendered output to known references; assert no unsupported content disappears silently. **Proof:** per-fixture receipts with exact source hashes and visual/structural comparisons.

**Gate 2 acceptance:** existing FireCraft files remain readable; native compatibility is demonstrated or explicitly bounded; unknown data follows PNG rules; malformed files fail safely; no document schema migration is implicit.

## Gate 3 — Document lifecycle, session and recovery integrity

- [ ] **55.18 — Introduce one document/session owner.** Implement the accepted ADR with a single authoritative document per open tab/session. Remove the dual active-document copy only after all call sites migrate. **Proof:** multi-tab switch/edit/save/close tests and no stale read/write path.
- [ ] **55.19 — Scope history and transactions per document.** Move undo/redo/history to the appropriate session owner; define gesture grouping, undo depth and cross-tab behavior. **Proof:** undo isolation and transaction/cancel tests across at least two documents.
- [ ] **55.20 — Version and migrate workspace snapshots.** Define snapshot schema versions, explicit migrations, invalid/corrupt snapshot handling and recoverable backup behavior. **Proof:** old-version fixtures and corruption/recovery tests.
- [ ] **55.21 — Make native persistence crash-safe.** Write snapshots via temporary file + atomic replacement where supported; preserve prior good snapshot; surface permission, disk-full, serialization and interrupted-write errors. **Proof:** injected failure and restart/recovery tests.
- [ ] **55.22 — Make browser persistence quota-safe.** Measure realistic document sizes, browser quota behavior and serialization costs; evaluate IndexedDB or equivalent for large document data. Remove silent omission as the default behavior; make quota/recovery outcomes explicit. **Proof:** browser tests for quota, large docs, reload, migration and recoverability.

**Gate 3 acceptance:** every document has one owner and independent history; save/reopen/recovery has no silent data loss on supported targets.

## Gate 4 — Unified mutations and truthful format capabilities

- [ ] **55.23 — Route edits through the shared mutation policy.** Migrate one representative panel operation, one canvas gesture, one menu/shortcut action and one automation action end-to-end; then migrate remaining direct write sites. **Proof:** source audit plus parity tests proving identical behavior.
- [ ] **55.24 — Enforce undo/dirty/cache/error invariants.** Every operation updates the correct history, dirty/recovery state and caches; failed/cancelled operations are atomic. **Proof:** tests for apply/undo/redo/failure/cancel/save-reopen.
- [ ] **55.25 — Add authoritative format capability metadata.** Declare read/write/partial/unsupported, layered/animated, limits and warnings per format. Drive dialog options and CLI/MCP validation from the same metadata. **Proof:** capability tests and no ghost read/write options.
- [ ] **55.26 — Verify import/export fidelity per format.** Create golden, round-trip, malformed-input and metadata tests for each claimed codec; test image dimensions, alpha, bit depth, profiles, frames, density and transparency. **Proof:** format matrix signed off per read/write surface; unverified formats remain disabled or clearly partial.

**Gate 4 acceptance:** no direct mutation bypasses remain; format claims are accurate; UI and automation use the same core behavior.

## Gate 5 — Structural simplification and debt reduction

- [ ] **55.27 — Refactor application coordinator state.** Extract cohesive session/workspace/tool/dialog state only where ownership is clear and tests exist. Keep orchestration explicit; avoid a generic event bus. **Proof:** smaller coordinator, stable API, tests and deletion test.
- [ ] **55.28 — Refactor canvas at behavioral seams.** Separate pointer routing, geometry/hit testing and read-only rendering only where each can be tested independently. Preserve focus loss, gesture cancel, DPI, selection and page-bound export semantics. **Proof:** regression and performance suites.
- [ ] **55.29 — Refactor layout and panels.** Complete registry-owned panel bodies, centralize geometry and panel state, isolate inspector value binding and remove duplicate controls. **Proof:** panel inventory tests, keyboard/focus tests and responsive screenshots plus interaction receipts.
- [ ] **55.30 — Refactor menus, shortcuts and automation boundaries.** Centralize stable action identity/shortcut resolution; keep MCP/CLI parsing separate from execution; every transport delegates to target app commands. **Proof:** parity table and integration tests.
- [ ] **55.31 — Decouple persistent domain data from egui.** Replace presentation-framework types behind explicit conversions and schema compatibility adapters. **Proof:** old/new serialized fixtures produce equivalent documents/renderings.
- [ ] **55.32 — Rationalize dependencies and features.** Use cargo tree, cargo tree -e features, cargo machete, dependency audit and WASM build graph. Remove unused or duplicate dependencies; make native-only dependencies target-specific; pin compatible versions. **Proof:** dependency diff, license/advisory disposition and binary/WASM measurements.
- [ ] **55.33 — Extend module-size and architecture gates.** Check all production and test Rust sources; report all offenders; make allowlist entries owned, justified and time-limited. Add lightweight checks for forbidden dependency direction or duplicated registries where maintainable. **Proof:** gate self-tests and zero new unexplained allowlist entries.

**Gate 5 acceptance:** code boundaries reduce change impact and coupling; all extractions are real; no duplicate behavior remains; builds remain stable.

## Gate 6 — Selective donor capabilities and product verification

- [ ] **55.34 — Complete donor feature crosswalk.** For every feature/issue/PR/branch choose verify, behavior port, selected source port, reference-only, defer, reject or close as superseded. Link to evidence/successor. **Proof:** updated migration register.
- [ ] **55.35 — Port the next approved pure algorithm or codec.** Pick only a gap with a target acceptance test, reviewed provenance and bounded dependency impact. **Proof:** focused PR and cross-implementation comparison.
- [ ] **55.36 — Reconcile raster/vector/text/effects capability claims.** Verify actual UI workflows, undo/redo, persistence and export before updating documentation. **Proof:** feature-specific receipts; incomplete items remain explicitly partial.
- [ ] **55.37 — Verify CLI/MCP/browser-host parity.** Test the same operations, errors, authorization and resource limits through each supported transport. **Proof:** transport parity suite and protocol contract tests.

**Gate 6 acceptance:** donor value is selectively integrated; no unaccounted donor source or issue is promoted; user-facing feature state matches evidence.

## Gate 7 — Cross-platform quality and release

- [ ] **55.38 — Extend behavior and accessibility tests.** Use the real headless harness and targeted egui_kittest/AccessKit checks for keyboard, focus, labels, dialogs and panel controls. **Proof:** scenario catalog with test IDs.
- [ ] **55.39 — Re-baseline performance and memory.** Measure open/edit/save/export, canvas frame time, large raster memory and WASM startup/bundle size on named systems. **Proof:** repeatable distributions and explicit budgets.
- [ ] **55.40 — Run native and browser acceptance.** Test install/launch/open/edit/save/reopen/export, clipboard, file picker, resizing, DPI, focus, recovery and package lifecycle on all claimed platforms. **Proof:** exact-SHA per-target receipts; build-only targets marked as such.
- [ ] **55.41 — Consolidate CI/release validation.** Ensure every workflow builds the same app source. Validate lockfile, toolchain, wasm-bindgen CLI, SBOM, provenance, package inventory, checksums, manifest and deployed bytes. **Proof:** green exact-SHA CI and artifact verification.
- [ ] **55.42 — Final donor/repository closeout.** Read full issues/PRs and inspect unique branch commits before disposition. Preserve tags/releases/history; close or archive only with successor links and owner approval. **Proof:** final branch/PR/issue disposition report.

**Gate 7 acceptance:** supported targets have evidence-backed workflow acceptance; every artifact maps to one SHA and one app implementation; donor work is accounted for.

## Final owner review

- [ ] **55.43 — Produce the consolidation certification report.** Summarize starting/ending SHA, architecture changes, format compatibility, model/session migration, mutation paths, files/refactors, donor files/commits reused, licenses/provenance, tests, performance, platform results, open risks, deferred scope and recommended next milestone. **Proof:** report linked from \`docs/PROGRESS.md\` and a review PR.

