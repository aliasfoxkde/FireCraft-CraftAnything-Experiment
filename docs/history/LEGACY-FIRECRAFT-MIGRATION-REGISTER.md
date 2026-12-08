# Legacy FireCraft → Experiment Repository Migration Register

> **Prepared:** 2026-11-26 (America/Chicago).
> **Target repository:** \`aliasfoxkde/FireCraft-CraftAnything-Experiment\`.
> **Donor/reference repository:** \`aliasfoxkde/FireCraft\`.
> **Companion plan:** [PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md](../planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md).
> **Rule:** this is an audit/disposition register, not authorization to mass-transfer, close or delete anything.

---

## 1. Migration principle

The Experiment repository is now the canonical FireCraft product. The old FireCraft repository is a donor/reference repository. Do not try to make the old repository the destination or merge both histories into a single unrelated Git graph.

Every legacy feature, ticket, PR and branch must be assigned one of these outcomes:

- **VERIFY IN TARGET** — appears to exist already in the experiment; re-run acceptance on the exact target SHA.
- **PORT BEHAVIOR** — valuable capability is missing; implement against the experiment model/API with tests.
- **PORT SELECTED SOURCE** — a self-contained algorithm/codec can be adapted after dependency, license, API and test review.
- **REFERENCE ONLY** — preserve design, issue or research details; no code transfer is justified.
- **DEFER** — keep in the future roadmap with owner/review trigger; do not block core stabilization.
- **EXTERNAL / DO NOT MIGRATE** — belongs to infrastructure, an organization proposal or a different project.
- **CLOSE AS SUPERSEDED / COMPLETE** — only after a canonical successor exists or exact acceptance evidence proves it is done.

Do not close any issue on the basis of the preliminary classification below. Read its full body, comments, linked PRs/tasks, labels and current code first.

## 2. Repository snapshots

### 2.1 Experiment target

| Item | Audit observation |
|---|---|
| Repository | [FireCraft-CraftAnything-Experiment](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment) |
| Default branch | \`main\` |
| Audited main SHA | \`e415a333f6a474bd738f47bb64d56704d711f1ce\` |
| Application version | \`0.3.0\` |
| Visible remote branches | \`main\`, \`fix/version-only-release-title\` |
| Open issues | 0 returned by GitHub issue search |
| Open PRs | [#13](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/pull/13) |
| Latest observed public release | [v0.3.0](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.0) |
| Tracked paths | 606 at the audited tree snapshot |

PR #13 is **20 files, +787/-249, two commits ahead and zero behind main** at the audit snapshot. Its title describes only the release-title tweak, but its patch also includes WASM image clipboard support, path-node selection/editing, file-browser sizing and UI changes. It requires a real code review and truthful PR description.

### 2.2 Legacy donor

| Item | Audit observation |
|---|---|
| Repository | [FireCraft](https://github.com/aliasfoxkde/FireCraft) |
| Open issues | 31 |
| Visible remote branches | 21 |
| Open PRs | #188 at audit time |
| PR #186 | Closed, unmerged |
| PR #187 | Closed, unmerged |
| PR #188 | Open; previous consolidation/1.0 handoff direction; now superseded in strategy, not yet closed |
| Tracked paths | 957 at the audited tree snapshot |
| Major source organization | Rust workspace with separate app, engine, document, I/O, format, vector, raster, composition, scripting and related crates |

### 2.3 Legacy remote branch inventory

These are names observed at the preparation snapshot. Refresh every ref before any action:

\`\`\`text
audit/parity-hardening-2026-11-22
climb/C4.08-selective-jpeg
climb/C8.04-missing-docs-campaign
docs/firecraft-v1-consolidation-handoff
feat/dev-roadmap-improvements
feat/experiment-merge
feat/inspector-field-sets
feat/phase1-visual-polish
feat/post-mvp-execution
feat/release-provenance
feat/wasm-cdn-deploy
feature/adam7-png-interlace
feature/issue-93-behavior-export
fix/ci-fresh-workspace-crates
fix/wasm-size-budget-repin
fix/web-deploy-p0
fix/xtask-gate-repair-2026-11-24
main
release/v0.2.5
review/post-mvp-execution
temp/consolidation
\`\`\`

Do not delete any of these from the legacy repository during this reset. Establish whether each branch has unique commits, an open/closed PR, active local worktree, stash, release dependency, or useful provenance. Keep any historical release branches/tags needed to reproduce v0.2.x.

---

## 3. Legacy PR register

| PR | Branch | Current state at audit | Disposition |
|---|---|---|---|
| [#186](https://github.com/aliasfoxkde/FireCraft/pull/186) | \`temp/consolidation\` | Closed, unmerged | Do not reopen/merge wholesale. Compare its unique production-readiness, WASM CDN, shell extraction, release and docs changes against the experiment. Port only justified behavior/specs. |
| [#187](https://github.com/aliasfoxkde/FireCraft/pull/187) | \`feat/experiment-merge\` | Closed, unmerged | The original experiment integration attempt is historical. Compare its diff with the current experiment \`main\` and PR #13; do not assume it is still the best or newest experiment snapshot. |
| [#188](https://github.com/aliasfoxkde/FireCraft/pull/188) | \`docs/firecraft-v1-consolidation-handoff\` | Open | Written for the former direction (merging into the root FireCraft repo). This register and the experiment-first plan supersede that strategy. After owner review, close #188 as superseded with a link to this repository's canonical plan. Do not merge it into the donor merely to preserve the old direction. |

The old PR heads are not complete substitutes for the experiment's current branch. Preserve the full patches and commits until the unique-change mapping is complete.

## 4. Legacy open issue inventory — 31 issues

The issue numbers and titles below were returned by GitHub search on 2026-11-26. The suggested disposition is **preliminary**. Confirm current state, full comments, linked PRs/tasks, tests, code and owner intent before closing or creating new issues.

| Legacy issue | Subject | Preliminary target decision | Evidence / next action |
|---|---|---|---|
| [#1](https://github.com/aliasfoxkde/FireCraft/issues/1) | ArtCraft-candidates incubation proposal | EXTERNAL / OWNER DECISION | Not an editor defect. Ask whether the owner still wants incubation/mirroring; record decision and do not migrate as a code task. |
| [#3](https://github.com/aliasfoxkde/FireCraft/issues/3) | Windows feature request | VERIFY IN TARGET | v0.3.0 includes a Windows x86_64 ZIP. Verify clean Windows 11 install/launch/edit/save/export; distinguish portable ZIP from installer and native GUI certification. |
| [#23](https://github.com/aliasfoxkde/FireCraft/issues/23) | Optimize panel and live preview | VERIFY / PORT BEHAVIOR | Experiment has an Optimize panel in its panel inventory. Confirm the live preview and actual exported bytes use the same configuration; migrate only remaining acceptance gaps. |
| [#24](https://github.com/aliasfoxkde/FireCraft/issues/24) | Animation timeline, onion-skin and playback | DEFER / PORT BEHAVIOR | Experiment has states and animated-format ambitions, but verify an actual timeline exists. Reuse the GIF order/duration/onion-skin acceptance criteria; keep post-core unless the target implementation is already close. |
| [#26](https://github.com/aliasfoxkde/FireCraft/issues/26) | CS6 keymap bindings | VERIFY IN TARGET | Experiment TASKS Phase 16.5 records keyboard-map unification/testing as complete. Re-run key-to-command and dialog-priority tests on current main; port only missing mappings. |
| [#27](https://github.com/aliasfoxkde/FireCraft/issues/27) | Main toolbar and CS6 menu rows | VERIFY IN TARGET | Experiment has 36 tools and 10 menus, with some visual QA still open. Verify visible affordances and command dispatch; do not import legacy shell code without need. |
| [#31](https://github.com/aliasfoxkde/FireCraft/issues/31) | Windows/macOS release assets need real build receipts | VERIFY / UPDATE | v0.3.0 now has Windows ZIP and macOS universal ZIP/DMG. Review exact tag workflow receipts, then run native-user install/workflow acceptance. |
| [#36](https://github.com/aliasfoxkde/FireCraft/issues/36) | GitForge Cargo registry/cache issue | EXTERNAL / DO NOT MIGRATE | Appears tied to the old GitForge runner pipeline. Determine whether it is fixed or belongs in GitForge infrastructure; migrate only if the experiment's current CI reproduces it. |
| [#37](https://github.com/aliasfoxkde/FireCraft/issues/37) | GitForge runner reap/health failure path | EXTERNAL / DO NOT MIGRATE | Runner service behavior is not editor product behavior. Transfer/link to the owning infrastructure project if still open. |
| [#42](https://github.com/aliasfoxkde/FireCraft/issues/42) | Baseline build receipts and artifact digests | VERIFY / CLOSE WHEN PROVEN | Compare v0.3.0 release manifest, package manifest, tag SHA, published asset hashes and workflow run. Keep any reproducibility gap as a new target issue. |
| [#45](https://github.com/aliasfoxkde/FireCraft/issues/45) | DEB desktop integration and install/remove/purge | VERIFY IN TARGET | v0.3.0 contains a DEB. Inspect package contents and test install, launch, file operations, upgrade, remove, purge and reinstall in a clean Debian/Ubuntu environment. |
| [#48](https://github.com/aliasfoxkde/FireCraft/issues/48) | Old PR #8 release-gate task | SUPERSEDED CANDIDATE | Its body says PR #8 closed unmerged and findings moved elsewhere. Verify all findings have canonical successors; close as superseded only after cross-references are complete. |
| [#49](https://github.com/aliasfoxkde/FireCraft/issues/49) | AppImage build | VERIFY IN TARGET | v0.3.0 publishes an AppImage. Check the exact build receipt, package contents, runtime dependencies and digest. |
| [#50](https://github.com/aliasfoxkde/FireCraft/issues/50) | AppImage inspection and launch | VERIFY IN TARGET | Download the public AppImage, inspect its contents and launch normally and with extract-and-run on a clean Linux host. |
| [#51](https://github.com/aliasfoxkde/FireCraft/issues/51) | AppImage clean-host functional smoke | VERIFY IN TARGET | Run create/open/edit/save/export smoke on the downloaded v0.3.0 AppImage; attach OS, host and digest. |
| [#52](https://github.com/aliasfoxkde/FireCraft/issues/52) | Flatpak bundle build | VERIFY IN TARGET | v0.3.0 publishes a Flatpak. Confirm immutable source/manifest, runtime/SDK, app ID, permissions and source SHA. |
| [#53](https://github.com/aliasfoxkde/FireCraft/issues/53) | Flatpak sandbox install/runtime smoke | VERIFY IN TARGET | Install the actual bundle in a clean user installation; test launch, portals/file access, open/edit/export, update and uninstall. |
| [#54](https://github.com/aliasfoxkde/FireCraft/issues/54) | RPM deferral decision | DEFER / OWNER DECISION | No RPM is listed in the experiment v0.3.0 release. Decide from user demand and packaging maintenance cost; do not add RPM merely to satisfy the old task list. |
| [#55](https://github.com/aliasfoxkde/FireCraft/issues/55) | Linux ARM64 assessment | DEFER / ASSESS | No ARM64 release asset was observed. Produce a target/toolchain/runtime cost assessment only if demand justifies it. |
| [#59](https://github.com/aliasfoxkde/FireCraft/issues/59) | Windows portable ZIP clean-VM smoke | VERIFY IN TARGET | Windows ZIP exists in v0.3.0. Test downloaded package on clean Windows 11; Wine is not a replacement for native acceptance. |
| [#60](https://github.com/aliasfoxkde/FireCraft/issues/60) | Windows installer lifecycle/upgrade/uninstall | RE-SCOPE / DEFER | v0.3.0 exposes a portable ZIP, not an MSI/Inno Setup installer. Decide whether a formal installer is a 1.x requirement; if so create a bounded target issue. |
| [#61](https://github.com/aliasfoxkde/FireCraft/issues/61) | Windows ARM64 assessment | DEFER / ASSESS | Not in the observed release. Assess demand and dependency/runner viability before promising support. |
| [#64](https://github.com/aliasfoxkde/FireCraft/issues/64) | macOS native install/launch and workflow | VERIFY / BLOCKED ON HOST | Build/package presence is not interactive macOS acceptance. Test drag-to-Applications, launch, open/edit/save/export, replacement and removal on supported macOS. |
| [#65](https://github.com/aliasfoxkde/FireCraft/issues/65) | Android feasibility decision | DEFER / FEASIBILITY GATE | Experiment is a desktop + WASM app; no native Android target was observed. Keep this as a decision only until toolkit, lifecycle, file access and touch interaction are proven. |
| [#66](https://github.com/aliasfoxkde/FireCraft/issues/66) | Native Android port | DO NOT START WITHOUT #65 | No native target/receipt. Do not copy a web wrapper and call it a native port. |

### 4.1 How to complete the ticket transfer

For each current donor issue/PR:
1. Read the full issue body, comments, labels, linked PRs, commits and relevant files.
2. Search the canonical target source and existing Phase/task files for the actual behavior.
3. Verify the current target with tests or a reproducible UI workflow.
4. Choose one final disposition: verified in target, port behavior, port selected source, reference only, defer, external/do not migrate, duplicate/superseded or not planned.
5. If target work remains, create one canonical target task with a clear acceptance test and link back to the donor issue.
6. Close or transfer the donor issue only after successor evidence or actual acceptance exists.
7. Do not copy every donor issue into the target issue tracker.

## 5. Feature migration matrix

The donor's 257 command IDs and documented CS6 verb parity are not proof of GUI completeness. Use the same workflow-level standard in the target.

| Feature group | Verify in target | Candidate donor value | Required acceptance |
|---|---|---|---|
| Fireworks PNG | Layered iTXt is target's current format | \`fwpng\`, \`doc::fwmap\`, \`mkTS\`/\`mkBT\`, unknown nodes | External source files open/edit/save/reopen; opaque data preserved; visual parity measured |
| Raster | Paint, retouch, selection and bitmap object behavior need feature-by-feature verification | Raster store, masks, pixel operations, clipboard and filters | Source-pixel mapping, clipping, selection, undo, cache invalidation and export |
| Vector | Paths, handles, transforms and booleans exist in varying depth | Geometry/path algorithms and boolean cases | Gesture sequences, edge cases, modifier/focus behavior and editable save/reopen |
| Text | Existing text editing and formatting are not universal typography parity | Text shaping/layout behavior and test vectors | Font, baseline, line breaking, text edits, exports and missing-font behavior |
| Effects | Existing live effect surface is not assumed equivalent | Compositor, masks, effect ordering and blend math | Reference images, alpha edges, effects, undo and export |
| Pages/states/symbols | Verify all persisted workflows | Advanced shared layers, symbol/nine-slice semantics | Multi-page save/reopen and export correctness |
| Import/export | Verify per format; don't infer from enum names | Additional codecs and native file parsing | Capability table, real-world corpus, metadata, alpha, frames, color/profile and errors |
| Automation | CLI/MCP available; workflow parity remains a test requirement | Command catalog, scripting and journal patterns | One operation implementation and consistent validation/errors across surfaces |
| WebOS | Host bridge exists | Legacy WebOS contract and integration cases | Versioned messages, origin checks, lifecycle, save and export receipts |

## 6. Evidence and source references to retain

### Experiment target
- \`AGENTS.md\`, \`CLAUDE.md\`, \`docs/architecture.md\`, \`docs/adr/\`.
- \`docs/TASKS.md\`, Phase 33 and Phase 38 task files, \`docs/PROGRESS.md\`.
- \`docs/planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md\`.
- \`docs/history/LEGACY-FIRECRAFT-MIGRATION-REGISTER.md\`.
- \`app/src/doc.rs\`, \`formats.rs\`, \`persistence.rs\`, \`app.rs\`, \`canvas.rs\`, \`layout.rs\`, \`menus.rs\`, \`mcp.rs\`.
- \`app/tests/\`, test fixtures, workflow receipts and release manifests.

### Legacy donor
- \`crates/fwpng/\`, \`crates/doc/\`, \`crates/io/\`, \`crates/engine/\`, \`crates/compose/\`, \`crates/raster/\`, \`crates/filters/\`, \`crates/vector/\`, \`crates/geom/\`, \`crates/text/\`, \`crates/color/\`, \`crates/scripting/\`, \`crates/webexport/\`, \`crates/app-cli/\`.
- Donor docs on Fireworks PNG structure, CS6 behavior, parity, command semantics, tests and format constraints.
- Donor commits, test fixtures and exact source SHAs must accompany any selected port.

---

## 7. Status refresh — 2026-12-07

This addendum refreshes the 2026-11-26 historical snapshot without rewriting it.

### Canonical target
- Current observed \`main\` SHA: [\`323c0609\`](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/commit/323c0609140fe666d7b97591635d621c39aeb184).
- Repository tree inspected: 977 entries, 727 files and 54 Rust files.
- Open target PR query at review time returned none. Branches include main, release preparation and active planning/handoff branches; this is a remote inventory only, not proof of local worktree state.
- Existing target architecture remains one application crate; there is no reason to merge the old workspace as a product architecture.
- New plan branch: \`plan/consolidated-app-implementation-2026-12\`.

### Legacy donor
- Current observed donor \`main\` SHA: [\`8ea41ee6\`](https://github.com/aliasfoxkde/FireCraft/commit/8ea41ee651f0d778a087dff47e8ecf89e84ee10f).
- Donor main still contains two separate Rust application trees: root workspace \`crates/*\` + \`web/\`, and excluded standalone \`app/\` with a separate lockfile.
- Donor release workflows build Linux artifacts from the root workspace while Windows/macOS/WASM use the standalone \`app/\`. This is a platform divergence risk and confirms why the donor is not the canonical target.
- The donor has a newer set of legacy issues/branches than the original 2026-11-26 inventory. Refresh all issue, PR and branch state before any disposition; this addendum is not permission to delete or close them.
- Donor package license metadata differs by tree (root workspace Apache-2.0, nested standalone app MIT) and decompiler/provenance notes remain an unresolved review item.

### New canonical execution references
- [Consolidated App Implementation Plan](../planning/CONSOLIDATED-APP-IMPLEMENTATION-PLAN-2026-12.md)
- [Phase 55 — Consolidated app and legacy donor integration](../tasks/phase-55-consolidated-app-and-legacy-donor-integration.md)
- [Consolidation Agent Handoff](CONSOLIDATION-AGENT-HANDOFF-2026-12-07.md)
- [Consolidation baseline and donor analysis](../research/consolidation-baseline-and-legacy-donor-analysis-2026-12-07.md)

Phase 55 is a detailed engineering expansion of the existing Phase 33 direction. It does not replace the migration register or authorize batch code/issue/branch migration.
