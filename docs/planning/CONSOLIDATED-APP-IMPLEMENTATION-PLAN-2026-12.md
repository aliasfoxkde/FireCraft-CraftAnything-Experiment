# FireCraft — Consolidated Application and Technical-Debt Execution Plan

> **Status:** proposed implementation program; no application refactor is authorized merely by this plan.  
> **Prepared:** 2026-12-07  
> **Canonical repository:** \`aliasfoxkde/FireCraft-CraftAnything-Experiment\`  
> **Plan branch:** \`plan/consolidated-app-implementation-2026-12\`  
> **Baseline:** \`main\` at \`323c0609140fe666d7b97591635d621c39aeb184\`  
> **Legacy donor:** \`aliasfoxkde/FireCraft\`  
> **Companion task file:** [Phase 55 — Consolidated app and legacy donor integration](../tasks/phase-55-consolidated-app-and-legacy-donor-integration.md)  
> **Agent handoff:** [Consolidation agent handoff](../history/CONSOLIDATION-AGENT-HANDOFF-2026-12-07.md)  
> **Evidence baseline:** [Consolidation baseline and legacy donor analysis](../research/consolidation-baseline-and-legacy-donor-analysis-2026-12-07.md)

---

## 1. Mission and intended result

Turn FireCraft into one coherent, maintainable, production-quality application by reducing duplicated behavior, ambiguous ownership, fragile state synchronization, oversized cross-cutting modules, format incompatibility and release inconsistency.

**The product remains the canonical Rust/egui application in this repository.** The older \`aliasfoxkde/FireCraft\` project is a donor/reference repository. Its useful behavior, test vectors, documentation and algorithms may be selectively ported, but it must not become a second active product implementation.

The intended end state is:

- One canonical repository, product history, version source, task ledger, roadmap, architecture authority and release process.
- One Rust application implementation shared by native desktop and WebAssembly.
- One document schema and one per-document editing/session owner.
- One authoritative route for document mutations, undo/redo, dirty tracking, cache invalidation and persistence.
- One file-format boundary with truthful capability declarations and tested import/export semantics.
- Native Fireworks PNG compatibility based on real external files, not FireCraft's own self-round-trip alone.
- Platform-specific behavior isolated behind narrow adapters without forking editor logic.
- Focused modules with explicit ownership and dependency direction; no arbitrary crate explosion or cosmetic extraction.
- Tests that prove document integrity, workflows, platform behavior, format fidelity, performance and accessibility.
- A release pipeline that builds the same source application on every platform and verifies the exact artifacts it publishes.
- A complete disposition for donor issues, PRs, branches, assets, code, research and historical release records.

This is a technical consolidation program, not a feature-count race. Do not expand into mobile, video, cloud collaboration, marketplace infrastructure or a new AI subsystem while P0 integrity and architecture risks remain unresolved.

## 2. Target architecture: one modular application

### 2.1 Preserve the target product architecture

Keep the existing application crate and improve it at its current behavioral seams. The default architecture is a modular monolith. A new library crate is justified only when it has a stable domain boundary, independent tests or reuse, a one-way dependency direction, a meaningful consumer, and a clear deletion test proving that the old owner no longer contains the implementation.

Do **not**:
- import the donor's whole 15-crate workspace;
- maintain parallel target and donor document models;
- maintain two command registries or two undo systems;
- add a generic event bus, service locator, plugin framework or abstraction layer without a concrete requirement;
- split source solely to satisfy a line-count target;
- duplicate platform-specific editing logic between native and WASM;
- preserve an interim donor implementation in production after its target replacement passes acceptance.

### 2.2 Logical ownership model

The following is a target responsibility map, not a demand to create exactly these structs or files. Phase 0/1 must inspect the real types and propose a tested migration.

| Responsibility | Owns | Must not own |
|---|---|---|
| **Document domain** | Serializable document content, pages/layers/objects, geometry and persistent resource references | egui widget state, OS paths, browser APIs |
| **Document session/tab** | One open document's selection context, undo/redo/history, dirty state, edit transaction, recovery identity | Global dock/theme/menu state |
| **Workspace state** | Open tabs, active tab, layout, panels, theme, tool palette placement and global shortcuts | A second mutable copy of the active document |
| **Application coordinator** | User intents, orchestration, tab lifecycle, command dispatch and cross-surface policy | Low-level drawing/painting and file-format byte parsing |
| **Mutation/command seam** | Validation, atomic apply, undo grouping, dirty state, cache invalidation and operation result | Widget-local mutable shadows of document data |
| **Rendering** | Read-only render inputs and canvas/panel presentation | Document mutation and file serialization |
| **Format service** | File detection, codecs, capability declarations, bounded parsing, import/export and metadata policy | Dialog layout or widget state |
| **Platform adapters** | Native file chooser, clipboard, config path, browser storage/download, window integration | Editor domain rules |
| **Automation adapters** | CLI/MCP/browser host protocol parsing and serialization | A second implementation of editor commands |

Prefer small owned substructures with private fields and methods over one public application struct containing all mutable state. Extract only when ownership and tests are clear.

### 2.3 One mutation route

All mutation surfaces should converge on one application-level policy:

\`Menu / shortcut / tool / panel / CLI / MCP / browser host
    -> user intent or typed operation
    -> validation and target resolution
    -> atomic document/session mutation
    -> undo record / transaction
    -> dirty and recovery state
    -> cache invalidation
    -> UI refresh and result
\`

The route can use typed requests and existing app methods. Do not port the donor's command catalog just because it is larger. First establish the target's actual cross-surface requirements. Introduce a registry only if commands need stable identities and consistent enumeration/dispatch across multiple surfaces; otherwise a small, typed dispatcher is simpler.

A mutation must not be split between an egui widget and a model helper such that one path records undo while another does not. Panel sliders, menu items, keyboard shortcuts, scripting, CLI and MCP must produce the same document result and failure semantics for the same operation.

### 2.4 Document and tab ownership

The existing \`FireCraft.doc\` / \`open_docs[active_doc]\` dual state is a known synchronization seam. Do not mechanically delete one field before its usages are mapped. First create tests for:
- editing an inactive tab;
- switching rapidly between tabs;
- save, save-as, save-all and close;
- dirty indicators and close confirmation;
- undo/redo after switching;
- duplicate/open-same-file behavior;
- restoring workspace after restart;
- tab reorder/close and active index correction.

Then choose one authoritative representation. A \`DocumentTab\` or \`DocumentSession\` may own the document plus history/dirty/selection state. The workspace should reference the active tab rather than clone its document into another mutable field. Use stable tab/session identity rather than relying only on an array index.

Undo/redo should normally be scoped to a document session. If any operation is intentionally workspace-wide, model and label it explicitly. No accidental cross-tab history.

### 2.5 Document model boundary

The target document model currently uses egui value types such as \`Color32\` and \`Vec2\`. Move persistent/domain values toward neutral types only after an explicit schema and serialization compatibility design. The UI should convert to/from domain values at the boundary. Preserve existing serialized files through migration/defaulting tests.

Do not rename fields, change floating-point semantics, change object identifiers or rewrite serialization as incidental fallout from module extraction.

### 2.6 File formats and capability metadata

Use one source of truth for each format's actual support. The target must distinguish:
- read supported;
- write supported;
- import/placement only;
- export only;
- partial fidelity;
- layered document preservation;
- animation/frame support;
- color/profile/bit-depth behavior;
- limitations and warnings.

Do not show a format as available merely because its enum variant or extension filter exists. User-facing dialog options, CLI help, automation validation, README claims and documentation should derive from or be checked against the same capability definition.

## 3. Consolidation guardrails

These rules apply to every phase.

1. **Preserve existing work.** Before editing, inspect branch, status, staged/unstaged/untracked/ignored files, local commits, stashes, worktrees, remote refs, open PRs and active agent ownership. Never reset, clean, prune, overwrite or force-push to recover a clean tree.
2. **Main remains untouched.** Implement only on the plan branch or focused branches created from its accepted successor. No direct pushes to main and no rewriting shared history.
3. **One workstream per PR.** Use small, independently reviewable changes. Do not mix format migration, editor UI and release engineering into one giant diff.
4. **One implementation per behavior.** When a replacement passes its evidence gate, remove the redundant route in the same or a subsequent bounded cleanup PR.
5. **Test first.** For a reproducible defect, add a failing regression test before changing production logic.
6. **Prove externally.** Self-round-trip is necessary but not sufficient for interchange formats. Use real independently-created files and expected outputs.
7. **No data loss by default.** If the app cannot safely preserve a construct, warn before a destructive save or retain the original opaque data.
8. **No unreviewed donor code.** Record donor path, source SHA, license, dependency impact, adaptation, tests and reviewer approval. Behavioral reimplementation is preferred.
9. **No fake completion.** A successful compile proves compilation. A static screenshot proves appearance. A command ID proves registration. None proves an end-to-end workflow.
10. **Exact SHA evidence.** Every test, screenshot, performance result and release receipt records source SHA, version, toolchain, platform/browser, command/scenario and outcome.
11. **No security downgrade.** Do not weaken lint, unsafe, fuzz, dependency, Aegis, CodeQL or release gates to make progress.
12. **Keep scope controlled.** Do not implement P2/P3 roadmap features as part of structural consolidation unless a dependency is explicitly approved.

## 4. Implementation sequence and phase gates

Each phase below depends on the previous gate. The detailed atomic tasks and proof obligations live in the [Phase 55 task file](../tasks/phase-55-consolidated-app-and-legacy-donor-integration.md). Phase 33 remains the existing cross-repository reset/migration authority; Phase 55 deepens the implementation work and must not duplicate its checklist elsewhere.

### Phase 0 — Preserve state and establish a reproducible baseline

**Objective:** know exactly what exists and protect it before code changes.

Actions:
- Inspect the agent's actual local checkout, worktrees, stashes, untracked assets, agent sessions, Git remotes, PRs and branch ownership.
- Record exact canonical main SHA and target branch SHA. Re-check that the target branch descends directly from the selected main baseline.
- Re-run target checks on the baseline: format, Clippy, tests, WASM check/build, coverage, audit/deny, documentation, module-size and performance gates available in the environment.
- Generate a Rust file-size/module inventory, dependency tree, Cargo feature tree, code ownership map, test inventory and file-format support matrix.
- Trace key workflows in source: new/open/save/save-as/save-all/close, multi-tab selection, undo/redo, autosave/recovery, raster edit, path edit, export, CLI/MCP.
- Reconcile open tasks and Phase 33/38/54 statuses with current source. A checked item is not accepted without evidence.

**Gate 0 exit:** baseline report identifies pass/fail/blocked/unverified separately; no local work has been lost; each major subsystem has an owner and current test status; the agent has one prioritized next task.

### Phase 1 — Freeze architecture and provenance decisions

**Objective:** prevent a new architecture fork during consolidation.

Actions:
- Write ADRs for canonical application topology, document/session ownership, mutation/undo policy, format adapter strategy, and donor-code provenance.
- Decide whether any target crate extraction is required. Default is no.
- Map the actual app state into domain, session, workspace, UI, file and platform responsibilities.
- Trace all mutation sites and classify them: intentional domain mutation, widget draft state, read-only presentation, persistence bookkeeping.
- Review donor license/provenance contradictions before any source import. Build a source-provenance table for candidate donor files.
- Define supported product surfaces: native desktop platforms and supported browsers. Separate “builds” from “accepted interactive workflows.”

**Gate 1 exit:** ADRs accepted; no unresolved design choice is hidden in implementation assumptions; donor source reuse is either approved per item or explicitly disallowed; target model remains canonical.

### Phase 2 — Native document-format compatibility foundation

**Objective:** safely understand and test both FireCraft's existing layered format and native Fireworks PNG structures.

Actions:
- Build a legally sourced external test corpus with provenance, hashes, expected parse behavior and expected visual output.
- Classify fixtures: target-produced layered file, native Fireworks file, raster-only PNG, unknown ancillary chunks, multiple metadata chunks, large bitmap/tile data, old versions, corrupt/truncated inputs, unsupported constructs.
- Inspect donor \`fwpng\` code and tests at an exact donor SHA. Build a data-structure map of \`mkTS\`, \`mkBT\`, node trees, object references, tile references and unknown-node behavior.
- Define a target-owned byte-preserving format boundary. The domain document should not contain PNG parser internals.
- Implement a bounded, streaming or memory-conscious chunk reader with length checks, CRC validation, ordering rules, limits and clear errors.
- Preserve opaque data with explicit copy/ordering policy. Respect PNG safe-to-copy/unsafe-to-copy semantics and known chunk order constraints.
- Keep the FireCraft \`iTXt\` payload readable and migratable. Do not break existing target files.
- Add external-file tests for open, render, edit, save, reopen and export. Test unsupported-content warnings and no-loss behavior.
- Fuzz parsing with bounded inputs and regression seeds.

**Gate 2 exit:** target-produced files remain backward compatible; native Fireworks compatibility is demonstrated with external corpus evidence or accurately marked partial; unknown ancillary data follows PNG rules; malformed/hostile files fail safely; an accepted ADR describes the format and migration strategy.

### Phase 3 — Document/tab state and persistence integrity

**Objective:** make multi-document editing reliable before more features are layered on top.

Actions:
- Establish one authoritative document state per tab/session.
- Migrate selection, active layer/page, tool-specific document context, undo/redo, history, dirty state and recovery identity into the correct scope.
- Replace index-only state where tab reordering/closing can invalidate identity.
- Audit all tab operations and persistence calls for stale references.
- Version the snapshot schema and implement explicit migrations from existing snapshots. Treat incompatible versions as a recoverable migration/backup path, not silent reset.
- For native persistence: write to a temporary file, flush/sync where supported, then atomically replace; preserve a last-known-good backup and recover from interrupted writes.
- For WASM: define storage behavior for quota limits and large documents. Evaluate IndexedDB or another suitable browser storage approach using measured requirements; do not silently discard document content.
- Make every save/restore failure visible, actionable and testable.
- Add restore/recovery tests for corrupt data, old schema, quota, permission failure, interrupted writes and multiple tabs.

**Gate 3 exit:** one authoritative active document per tab; independent history/dirty state; no stale-tab mutation; save/reopen/recovery works on supported targets; no silent document omission.

### Phase 4 — One mutation, undo and command policy

**Objective:** eliminate fragmented edit semantics.

Actions:
- Trace every document write from canvas tools, property panels, menus, shortcuts, dialogs, file operations, MCP, CLI and browser host requests.
- Define a common mutation contract: validate target; begin operation/transaction; apply; record undo; update dirty/recovery; invalidate caches; report result.
- Route all edits through the common seam. Keep UI-local drafts separate until commit/cancel.
- Group pointer gestures into coherent undo transactions, with explicit cancel/focus-loss behavior.
- Ensure repeated slider drags do not create unbounded undo entries.
- Ensure failures are atomic: document, history and dirty state remain consistent.
- Establish an explicit policy for non-document settings (workspace layout, preferences) versus document mutations.
- Remove redundant command logic only after cross-surface parity tests pass.

**Gate 4 exit:** the same operation produces equivalent results through each supported surface; undo/redo and dirty semantics are consistent; no panel can silently mutate the model outside the policy.

### Phase 5 — Structural refactoring and code-quality debt reduction

**Objective:** make future changes local, reviewable and safer.

Proceed in dependency order:
1. **Application coordinator/state:** move owned state into cohesive session/workspace/tool/dialog/persistence state groups where tests prove clear ownership.
2. **Canvas:** separate pointer/gesture routing, geometry/hit testing and rendering only where each has a stable input/output contract. Keep rendering read-only.
3. **Layout/panels:** retain the panel registry and pure geometry; separate panel state, chrome, panel bodies and property bindings without duplicating registries.
4. **Menus/shortcuts:** centralize action identity and shortcut conflict policy; remove duplicate dispatch branches.
5. **Document model:** replace UI types in persistent data with neutral primitives behind compatibility conversions and schema tests.
6. **Formats:** split codecs by format or coherent family only after byte-level behavior tests exist.
7. **MCP/CLI/host:** separate transport parsing/serialization from editor command execution while preserving one behavior implementation.
8. **Dependencies:** inspect duplicate versions, unused features, native-only dependencies accidentally compiled for WASM and large transitive costs. Change one group at a time and benchmark.

A module extraction must include:
- a clear owner and public API;
- the smallest set of types needed;
- no back edge into unrelated UI;
- tests at the new seam;
- no forwarding wrapper that leaves real implementation in the old module;
- a measured improvement to coupling, reuse, testability or compile/build cost.

**Gate 5 exit:** module map matches actual code; no duplicate implementation remains from extraction; all structural changes are behavior-neutral with regression tests; new architecture docs and ADRs match source.

### Phase 6 — Selective donor capability integration

**Objective:** bring in valuable donor functionality without importing its architecture.

For each donor capability, use this sequence:

1. Verify the target gap exists in source and a user-visible workflow.
2. Identify the donor implementation and exact commit/path/tests.
3. Compare its behavior, data model, errors, performance and platform dependencies.
4. Review license/provenance and dependency changes.
5. Choose one disposition: verify target, port behavior, port selected source, reference only, defer or reject.
6. Write a target-side acceptance test before implementation.
7. Implement at the target's existing seam.
8. Compare against donor outputs/fixtures where legally permissible.
9. Run native and WASM checks.
10. Delete any now-redundant target logic only when replacement evidence passes.

Likely priority order:
- native Fireworks PNG and unknown-data preservation;
- high-value codecs/import/export and visual fidelity;
- path/vector and raster editing algorithms where the target has specific gaps;
- mask/effect/compositor behavior;
- typography and text layout;
- scripting/automation only after command semantics and sandbox constraints are established.

Do not migrate features based on command counts or documentation claims alone. A command that works through MCP but lacks a discoverable user-facing workflow is not a complete GUI feature.

**Gate 6 exit:** every imported donor capability has provenance and a target acceptance suite; no donor crate or second application tree is active; target feature docs correctly describe surface-level completeness.

### Phase 7 — Reliability, accessibility, performance and platform parity

**Objective:** make the same product dependable across its supported targets.

Quality work:
- Use existing headless egui harness for logic/layout and add focused \`egui_kittest\` or equivalent interaction/accessibility tests where useful.
- Test keyboard/focus navigation, names/labels, tooltips, dialogs, contrast, screen-reader exposure and narrow layouts.
- Keep screenshots/snapshot baselines for visual regression, but never use them as the only proof of interaction.
- Test native desktop and browser workflows separately: open, save, export, clipboard, drag/drop, keyboard, resizing, DPI, floating panels/windows and recovery.
- Record known eframe/WASM limitations instead of claiming identical OS behavior.
- Benchmark large documents, object counts, raster sizes, path complexity, panel density and frequent pointer motion. Record median and tail distributions with hardware/build/toolchain; avoid timing assertions dominated by shared-runner noise.
- Track WebAssembly bundle bytes, cold start, memory and interaction responsiveness. Test on lower-spec supported browsers/devices.
- Fuzz untrusted parsers and file paths; ensure allocations/recursion/metadata are bounded.
- Review AI/MCP/host message boundaries for permission and data-leak behavior, without expanding AI features as part of consolidation.

**Gate 7 exit:** core workflows have native and browser receipts; no open P0 data-loss/corruption issue; accessibility and platform gaps are explicit; performance budgets are reproducible.

### Phase 8 — Build, CI, package and release consolidation

**Objective:** ensure all published targets use the same product implementation and commit.

Actions:
- Ensure the one \`app/\` source and lockfile drive native and WASM builds.
- Pin toolchain, target and wasm-bindgen CLI to a compatible, tested set.
- Keep Linux, Windows, macOS and WASM build checks, with interactive acceptance distinguished from compilation.
- Reconcile local \`scripts/ci-local.sh\` and GitHub Actions so the same required gates run from a clean checkout.
- Keep cargo fmt, strict Clippy, full tests, docs, dependency and license checks, CodeQL, fuzz/property suites, coverage floor, format corpus, performance and WASM smoke.
- Add a release matrix that includes artifact SHA, source SHA, toolchain, target triple, runner/OS, package verification and user-workflow status.
- Generate SBOM from the canonical app dependency graph, not a donor workspace graph.
- Validate package contents, licenses, artifact inventory, checksum, manifest and deployment bytes before publication.
- Require explicit human review/approval for stable production releases.
- Preserve immutable release tags/assets; no retagging or silent asset replacement.

**Gate 8 exit:** same source application on every platform; exact-SHA CI green; generated SBOM matches shipped app dependency graph; artifacts and checksums verified; platform acceptance labels are truthful.

### Phase 9 — Donor/repository closeout and steady-state operations

**Objective:** finish the migration accounting without deleting history prematurely.

Actions:
- Revisit every donor issue, PR, branch, release, feature and reusable sample in the migration register.
- Record each disposition and successor task/PR or rationale.
- Read complete issue bodies/comments and review PR diffs before closing anything.
- Preserve donor tags, published releases, original PR discussion and unique provenance.
- Do not remove donor files/branches or archive the donor repository until the owner explicitly approves after review.
- Keep canonical task ledger, roadmap, architecture, audit, docs and public claims aligned.
- Deliver a final consolidation report with what was implemented, reused, deferred, rejected and remains unverified.

**Gate 9 exit:** no useful donor work is unaccounted for; the canonical repo remains the sole active implementation; project docs and task statuses match the current source.

## 5. Cross-cutting technical requirements

### 5.1 Document-format safety

- Every chunk length, offset and allocation is checked before slicing or allocating.
- CRCs are validated and error policy is explicit.
- Chunk order and safe-to-copy rules are respected.
- Unknown chunks/nodes retain source bytes and provenance whenever allowed.
- Unsupported constructs never disappear silently on save.
- File writes are atomic where platform APIs permit; failure leaves original file intact.
- Import/export reports distinguish exact fidelity, compatible conversion, partial conversion and unsupported content.
- Tests include external files, not just FireCraft-produced fixtures.
- Fuzz tests are deterministic/reproducible and promote every discovered crash to a regression test.

### 5.2 State/undo safety

- A failed operation must not partially mutate the document.
- A cancelled dialog or gesture must not commit a partial operation.
- Undo grouping is user-meaningful.
- History belongs to the document session unless explicitly designed as workspace-wide.
- Save/restore must not drop edits or accidentally reapply transient UI state.
- Cache keys include the relevant document/session/version identity.
- A saved document reopens into an equivalent editable state.

### 5.3 Code structure and module size

Use the current module-size budget as a signal, not a design objective. Keep a module focused on one cohesive behavior. New files should reduce ownership overlap, import cycles, shared mutable state or test setup. The size gate should inspect production and test Rust sources across the complete application tree, report all offenders and use a reviewed, time-limited allowlist. Do not add blanket lint suppressions or split one feature across many one-function files.

### 5.4 Dependency and platform policy

- Target-specific dependencies must remain target-specific.
- Keep the WASM dependency graph free of native-only dependencies.
- Review cargo tree/feature unification before adding features.
- Avoid unnecessary format codec defaults that balloon binary and WASM size.
- Use cargo-deny/advisory policy and record accepted advisories with reachability, impact and review triggers.
- No network/account dependency for core local editing.

### 5.5 Coverage and performance

Do not set an ungrounded 99% coverage target. Measure line/function/region/branch coverage separately, make denominators explicit and increase floors only after exact-toolchain receipts. Prefer critical behavior paths and failure-path coverage over tests that merely execute code.

Performance tests must identify build mode, hardware, OS, graphics backend, document characteristics, warm/cold state and distribution. A single timing number without this context is not a reliable gate.

## 6. Acceptance matrix

The consolidated product is not complete until these end-to-end workflows pass on each claimed surface.

| Workflow | Required checks |
|---|---|
| First launch/new document | startup, defaults, create, resize, no stale state |
| Open/import | supported type detection, malformed input, unsupported-content warnings, path handling |
| Edit vector | create/select/node edit/transform/align/group, cancel, undo/redo |
| Edit raster | import, pixel edit, selection/mask/retouch as claimed, target mapping, cache invalidation, undo/redo |
| Text/effects | edit text, formatting, effect preview and final export consistency |
| Multi-tab | switch, reorder, save, close, dirty prompt, undo isolation |
| Native file | save, overwrite, permission failure, crash/interrupted write, reopen |
| Browser persistence | quota failure, old schema, corrupt snapshot, reload and recovery |
| Interchange | external Fireworks file import, edit, save/reopen, export and visual comparison |
| CLI/MCP | same operations and errors as application service, bounded payloads |
| Accessibility | keyboard/focus, labels/roles, screen reader tree where supported, zoom/layout |
| Release | install, launch, open, edit, save, export on actual target OS/browser |

For every workflow record: source SHA, app version, platform/OS or browser version, test steps, expected results, actual results, artifacts/screenshots/logs and unresolved limitations.

## 7. Definition of done

The consolidation program is complete only when all of the following are true:

- [ ] One canonical app implementation and one canonical task/roadmap/release authority.
- [ ] No active donor UI/editor/document model is shipped or maintained as a second product.
- [ ] Native Fireworks PNG compatibility has an explicit tested policy with external corpus evidence; any unimplemented scope is clearly reported.
- [ ] Document and tab ownership has one authoritative representation; undo/redo is scoped correctly.
- [ ] Persistence is versioned, recoverable and never silently drops document data.
- [ ] All user-visible document mutations share one undo/dirty/cache policy.
- [ ] File-format capabilities are accurate and individually verified.
- [ ] Large modules are refactored at real behavior seams; no forwarding-only modules or duplicated registries remain.
- [ ] Core native and browser workflows pass on every claimed platform.
- [ ] Security/dependency/provenance findings are reviewed and dispositioned.
- [ ] Exact-SHA CI, SBOM, checksums and release manifest verify the shipped artifacts.
- [ ] Donor issues/PRs/branches/features/assets/releases have documented dispositions and preserved history.
- [ ] README, feature matrix, tutorials, release pages and support claims reflect observed evidence.
- [ ] Final owner review documents known limitations and deferred scope.

This is an acceptance standard, not a claim that the current repository already satisfies it.

## 8. Agent execution policy

The agent must follow [Phase 55](../tasks/phase-55-consolidated-app-and-legacy-donor-integration.md) in order and use the [copy/paste handoff](../history/CONSOLIDATION-AGENT-HANDOFF-2026-12-07.md). Complete one atomic task at a time. Do not jump to a later phase because it appears easier. Stop at decision gates requiring owner/legal input. Every completed task needs exact evidence and a progress entry. Keep the working tree green and submit focused PRs for review; never merge or publish a production release autonomously.
