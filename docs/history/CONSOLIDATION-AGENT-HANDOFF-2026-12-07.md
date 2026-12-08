# Agent Handoff — FireCraft Consolidated App Implementation

> **Mission:** execute the consolidation program in this repository, one verified task at a time.  
> **Canonical repository:** \`aliasfoxkde/FireCraft-CraftAnything-Experiment\`  
> **Donor/reference repository:** \`aliasfoxkde/FireCraft\`  
> **Plan:** [CONSOLIDATED-APP-IMPLEMENTATION-PLAN-2026-12.md](../planning/CONSOLIDATED-APP-IMPLEMENTATION-PLAN-2026-12.md)  
> **Tasks:** [Phase 55](../tasks/phase-55-consolidated-app-and-legacy-donor-integration.md)  
> **Baseline evidence:** [Consolidation Baseline](../research/consolidation-baseline-and-legacy-donor-analysis-2026-12-07.md)  
> **Cross-repository authority:** [PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md](../planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md), [LEGACY-FIRECRAFT-MIGRATION-REGISTER.md](LEGACY-FIRECRAFT-MIGRATION-REGISTER.md)

## Copy/paste execution instructions

You are the implementation agent. Your job is not to produce another roadmap or to start a speculative rewrite. Your job is to execute Phase 55 to completion against the canonical target architecture, preserve data and existing work, and leave one polished, maintainable FireCraft application.

### Mandatory rules

1. Read \`AGENTS.md\`, \`CLAUDE.md\`, \`docs/architecture.md\`, \`docs/TASKS.md\`, the plan, Phase 55 and the migration register before editing.
2. The canonical product is this repository. The old \`aliasfoxkde/FireCraft\` repository is a donor/reference only. Never merge unrelated histories or revive the old root workspace as a second app.
3. Inspect the actual local working tree, branch, remotes, untracked/ignored files, stashes, worktrees, local commits, active agents and PRs. Preserve all attributable work. Never reset, clean, overwrite, force-push or delete anything to create a clean starting point.
4. Start with **55.1**. Do not begin application refactoring until Gate 0 is completed and reported. Do not skip gates or mark dependent tasks complete speculatively.
5. Work one atomic task/vertical slice at a time. One focused commit and PR per logical slice when practical. Keep the build green. Do not combine unrelated feature, format, UI and release changes.
6. For a reproducible defect, add a failing regression test first. Every completed task must include exact source SHA, changed files, test commands/results, evidence and remaining limits.
7. All document mutations must converge on the target application's one mutation policy. Do not create parallel command registries, document models, sessions or platform editor implementations.
8. Keep the target's app architecture as a modular monolith unless a measured and ADR-approved boundary justifies a separate crate. Do not add abstractions for aesthetics.
9. Do not port donor code until the exact donor path/commit, license, provenance, dependency impact and behavioral tests have been reviewed. Prefer behavior-level ports and target-owned adapters.
10. Do not claim Fireworks \`.fw.png\` compatibility from FireCraft self-round-trips. Use independently created samples with known provenance. Respect PNG CRC, bounds, chunk ordering, safe-to-copy and unknown-data rules.
11. Never silently drop document data. If an unsupported construct cannot be preserved safely, stop the destructive operation or clearly warn and require deliberate user approval.
12. Do not weaken CI, lints, fuzzing, security scans, coverage floors or release validation to make a task pass.
13. Update \`docs/TASKS.md\`, the Phase 55 task file, affected feature/architecture docs and \`docs/PROGRESS.md\` as required by repository rules. Do not create another task ledger.
14. No autonomous merge, stable release or production deployment. Submit reviewable PRs and wait for owner approval at decision gates. Follow repository push authorization and branch rules.
15. If you discover an architectural, licensing or compatibility decision outside the approved plan, stop at the gate, document options and evidence, and request owner review rather than silently choosing a risky direction.

### Execution order

**Step 1 — Gate 0 / baseline**
- Execute tasks 55.1–55.5.
- Generate source/test/dependency inventories, module-size metrics, format capability matrix and source-backed workflow map.
- Re-run available checks on the exact baseline. Separate PASS, FAIL, BLOCKED and UNVERIFIED.
- Compare current status with Phase 33, Phase 38 and Phase 54. Identify duplicated or superseded work.
- Deliver a short Gate 0 report and the single next recommended task. Do not refactor yet.

**Step 2 — Gate 1 / decisions**
- Execute tasks 55.6–55.10.
- Produce architecture and format ADR proposals.
- Resolve document/session ownership and mutation semantics from current source and tests.
- Complete file-level donor provenance/license review. The donor's Ghidra/decompiler notes conflict with its own clean-room rule; do not copy ambiguous source.
- Stop for owner review if decisions affect document schema, compatibility or legal provenance.

**Step 3 — Gate 2 / file compatibility**
- Execute tasks 55.11–55.17.
- Build and document the external file corpus before parser implementation.
- Compare target iTXt serialization with donor native \`mkTS\`/\`mkBT\` structures.
- Build a bounded, tested adapter. Preserve opaque data under PNG copy/ordering rules.
- Add malformed/boundary/fuzz cases. Prove open/render/edit/save/reopen/export with external fixtures.
- Do not replace the target \`Document\` model with the donor model.

**Step 4 — Gate 3 / session and persistence**
- Execute tasks 55.18–55.22.
- Eliminate duplicate mutable active-document state after migration tests exist.
- Scope history/undo/redo correctly per document session.
- Add snapshot version migrations, backup/recovery, atomic native persistence and tested browser quota handling.
- Do not allow an oversized document to disappear from recovery without explicit, visible user choice.

**Step 5 — Gate 4 / mutation and formats**
- Execute tasks 55.23–55.26.
- Route canvas, inspector, menu, shortcut, CLI, MCP and browser-host edits through the same mutation contract.
- Verify undo grouping, dirty state, cache invalidation, cancellation and atomic failure semantics.
- Generate truthful format capability metadata for UI and automation.

**Step 6 — Gate 5 / structural simplification**
- Execute tasks 55.27–55.33 in dependency order.
- Refactor \`app.rs\`, \`canvas.rs\`, \`layout.rs\`, panels, menus, document types and formats only at stable seams.
- For each extraction, include a deletion test: after moving the behavior, the old owner must no longer implement it.
- Remove unused/duplicate dependencies only after checking Cargo features, platform targets, licenses, bundle size and regression tests.
- Extend module/dependency checks without arbitrary blanket suppressions.

**Step 7 — Gate 6 / donor capability integration**
- Execute tasks 55.34–55.37.
- Crosswalk all relevant donor features, issues, PRs and branches.
- Pick the next smallest high-value capability with a proven target gap and acceptance test.
- Port one vertical slice at a time. Update the migration register and preserve historical links.

**Step 8 — Gate 7 / production verification**
- Execute tasks 55.38–55.42.
- Run interaction/accessibility, fuzz, format, performance, memory, browser and native acceptance.
- Ensure every platform builds the same app implementation.
- Verify SBOM, checksums, manifest, package inventory, release provenance and deployed bytes on the exact SHA.
- Complete donor issue/PR/branch dispositions only after full review and successor evidence.

**Step 9 — Final certification**
- Execute task 55.43.
- Produce the owner review report with exact starting/ending SHAs, decisions, architecture, code changes, format compatibility, test/CI receipts, platform results, donor reuse/provenance, issue/branch closeout, deferred scope and remaining blockers.
- Do not mark the program complete while any P0 data-loss, file-corruption, duplicate-app, license/provenance or release-integrity issue is unresolved.

### Definition of a finished task

A task is done only when:
- implementation and tests exist at the intended behavior seam;
- the exact relevant commands pass on the task's commit;
- affected docs and task status are updated;
- no duplicate implementation is left behind;
- evidence is attached or linked;
- known platform limitations are identified;
- the next task is concrete and dependency-safe.

### Required handoff format after each task

Report:
1. Task ID and status.
2. Starting and ending branch/SHA.
3. Files changed and why.
4. Tests and exact results.
5. Runtime/visual/platform evidence.
6. Donor source/provenance/licensing, if applicable.
7. Risks, open questions and remaining limitations.
8. Next task and dependencies.

**Start with 55.1. Do not jump ahead.**
