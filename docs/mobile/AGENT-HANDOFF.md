# Agent Handoff — FireCraft Mobile and Adaptive Workspace

## Critical correction: stop work in the wrong repository first

The previous handoff incorrectly named `aliasfoxkde/FireCraft` as the destination. That was an error. The implementation target is **`aliasfoxkde/FireCraft-CraftAnything-Experiment`**. Its own `AGENTS.md` says it is the canonical FireCraft application; the older `aliasfoxkde/FireCraft` repository is a historical/reference donor.

**Do not continue implementation in `aliasfoxkde/FireCraft`. Do not commit, push, open a PR, or create further planning files there.** Do not delete or reset anything there either: the user reports work may already have started in that checkout.

### Safely preserve and report work already started in the wrong checkout

Before switching or discarding any local state:

1. Record the repository root, `git remote -v`, current branch, HEAD SHA, and `git status --short --branch`.
2. Capture both staged and unstaged diffs (`git diff --cached` and `git diff`), plus the list and contents of untracked files.
3. Record any commits already created locally and whether the wrong-repository branch has been pushed.
4. Preserve uncommitted work non-destructively (for example, save patches and copy untracked files to a safe location outside the checkout). Do not run `git reset`, `git clean`, branch deletion, force-push, or overwrite files.
5. Report what was changed, what was committed/pushed, and where the preserved work is located.
6. Only after preservation, open/clone the correct repository below. Review any wrong-repository work as a source of ideas, not as a patch to apply blindly. Port only changes that are genuinely relevant to this project, after reconciling them with current source and architecture.

If there are no changes in the wrong checkout, state that explicitly. Do not guess.

---

## Correct repository and branch

**Implementation repository (the only FireCraft target for this task):**  
https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment

**Planning branch:**  
`plan/mobile-adaptive-workspace`

**Separate WebOS host repository:**  
https://github.com/aliasfoxkde/ArtCraft-WebOS

**Historical/reference repository only — not the target:**  
https://github.com/aliasfoxkde/FireCraft

All mobile/adaptive workspace specs, source changes, tests, task records, and FireCraft PRs belong in `FireCraft-CraftAnything-Experiment`. WebOS host changes belong in `ArtCraft-WebOS`, coordinated through a reviewed contract. Do not split the FireCraft editor implementation across repositories.

## Read first

In the correct repository, read:

1. `AGENTS.md`
2. `CLAUDE.md`
3. `docs/TASKS.md`
4. `docs/AUDIT.md`
5. `docs/architecture.md` and relevant `docs/adr/`
6. `docs/PROGRESS.md`
7. `docs/mobile/README.md`
8. `docs/mobile/CODEBASE-AUDIT.md`
9. `docs/mobile/PRODUCT-SPEC.md`
10. `docs/mobile/RESPONSIVE-UX.md`
11. `docs/mobile/CANVAS-ZOOM-AND-PRESENTATION.md`
12. `docs/mobile/INPUT-AND-CONTEXT-MENU.md`
13. `docs/mobile/STYLUS-AND-TEXT-INPUT.md`
14. `docs/mobile/PWA-AND-WEBOS.md`
15. `docs/mobile/IMPLEMENTATION-ROADMAP.md`
16. `docs/mobile/TESTING-AND-ACCEPTANCE.md`
17. `docs/mobile/TASKS.md`

Also inspect any current `NEXT`, `HANDOFF`, active PR or issue references that actually exist. Do not assume a document exists based on its name.

## Product requirements

FireCraft must offer equal editing capability and quality on desktop, tablet, phone, and PWA. Do not create a reduced mobile editor, second document model, independent serializer, or React replacement. Desktop remains the quality baseline and must not regress.

- **Phone:** collapse all permanent desktop docks/panel bodies; use remaining viewport for canvas; compact top action bar; grouped tool-family navigation; panel navigator/sheets for every panel; grouped scrollable File menu; radial context menu by default with List alternative; multitouch pan/pinch; safe long-press; canvas-focused and immersive modes with exact prior-state restoration.
- **Tablet:** a distinct adaptive professional workspace with portrait/landscape-specific behavior, contextual panels, touch-friendly controls, and preserved panel state.
- **Desktop:** preserve professional layout, dock behavior, keyboard shortcuts, menus, tools, floating panels, and existing workflows.
- **All profiles:** every implemented tool, panel, command, document operation, import/export workflow and undo behavior remains reachable. A hardware capability that is genuinely unavailable may be reported as unavailable; screen size alone is not grounds to remove a feature.

PWA requires standalone display where supported, flexible orientation, safe-area/VisualViewport handling, offline application-shell launch, version-consistent JS/WASM caching, safe updates, and recovery. WebOS remains a separate host: it owns shell/lifecycle/storage/permissions; FireCraft owns editor/document state and responsive presentation within the host viewport.

## Critical Fit in Window rule

Do not hard-code first-launch zoom to 50%, 75%, or any device-specific percentage. Do not invent a second mobile zoom formula.

The current source snapshot identifies:
- `app/src/canvas.rs` measuring the actual available canvas rectangle into `app.canvas_size`.
- `app/src/app.rs` with `fit_in_window()`, `apply_fit_from_canvas()`, and `apply_fit()`.
- The current fit uses the real page and canvas dimensions with a 90% margin.
- A pending-fit lifecycle is consumed after the canvas size becomes known.

Re-open the current source before changing it. Reuse the existing **Fit in Window** calculation as the single fit implementation. Replace the fixed initial `0.50` policy with a pending first-frame fit after responsive layout has measured the actual canvas rectangle.

**Never use Fit Canvas to Contents for viewport fitting.** It is a document operation that computes content bounds and can change document dimensions/object positions.

On resize/orientation/profile changes:
- Refit only when the active view policy is Fit.
- Preserve manual zoom and focal point as far as possible.
- Never resize, crop, or rotate the document automatically.
- Add tests proving document geometry, saved content, and dirty state do not change from responsive layout alone.

## First task: Phase 0 audit only

After preserving any work in the wrong checkout, start from the correct repo:

```bash
git clone https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment.git
cd FireCraft-CraftAnything-Experiment
git fetch origin
git checkout plan/mobile-adaptive-workspace
git status --short --branch
```

If the correct repository is already checked out, verify its `origin`, path, branch, and clean/dirty state before doing anything. Never assume the current working directory is correct.

**Do Phase 0 only; do not start feature implementation yet.**

1. Fetch current `main`, the planning branch, and relevant pull requests in this repository. Record exact SHAs and current state.
2. Re-read current repo instructions, task ledger, audit, architecture, progress log, and applicable ADRs.
3. Inspect the actual current `app/src/` code. The docs are a guide; current source is authoritative.
4. Produce an in-repository source/behavior map for app state, workspace, canvas/pointer input, menus, tools, panels, commands, dialogs, native/WASM startup, browser shell, and related tests. There is no cross-repository migration crosswalk to make.
5. Regenerate the current tool, panel, menu, and command inventories from authoritative source registries. Confirm or correct the 36-tool, 21-panel, and 10-menu snapshot.
6. Identify which responsive, compact-width, touch, multitouch, stylus, PWA, browser, and WebOS-related behaviors already exist, partially exist, or are missing. Attach file/symbol references.
7. Run the current repository's local CI script, native/desktop tests/build, WASM build, and available browser gates before changes. Record exact commands, toolchain, environment, SHA, results, and limitations. Do not claim a device/browser test that was not run.
8. Inspect ArtCraft WebOS current registry, package version, host protocol and storage/lifecycle behavior separately. Do not edit WebOS in this phase.
9. Inspect any work preserved from the wrong repository and report it separately. Do not apply it until the correct implementation seam is understood.
10. Update `docs/mobile/CODEBASE-AUDIT.md` and root task/docs only where current evidence requires it. Respect the root task-ledger conventions.

### Phase 0 deliverable

Return:
- Correct repository path, remote, branch, source SHA.
- Wrong-checkout recovery report: exact work found, preserved paths/patches, commits/push status.
- Current module/source map with key symbols and test locations.
- Verified tool/panel/menu/command inventory.
- Baseline command results and existing browser/device evidence.
- Gap list ranked P0/P1/P2 with source references.
- Proposed small implementation PR slices, dependencies, risks, and blockers.
- Clear statement of what remains unverified.

Do not start Phase 1 until the Phase 0 report is complete and reviewed.

## Implementation sequence after Phase 0 approval

1. Responsive profile/resolution model and Fit in Window first-frame behavior.
2. Phone canvas-first shell, tool families, panel navigator/sheets, grouped File menu.
3. Gesture arbitration and multitouch navigation.
4. Shared ContextActionModel, radial and list renderers.
5. Tablet portrait/landscape workspace.
6. Stylus/brush sampling and mobile text/IME.
7. PWA manifest, safe viewport, versioned offline cache, update and recovery lifecycle.
8. Joint FireCraft/WebOS contract and host integration, with host code in WebOS repo.
9. Physical-device certification, accessibility and performance.

Use small vertical slices and narrow regression tests. Root `docs/TASKS.md` is the single live task ledger; the mobile task file is only a proposed decomposition until approved. Follow existing repository contribution, test, docs, and release rules.

## Non-negotiable constraints

- All FireCraft implementation, tests, and task records stay in `FireCraft-CraftAnything-Experiment`.
- Do not continue or publish implementation work to the historical `FireCraft` repo.
- Preserve and report any work already made in the wrong checkout; do not destroy it or blindly port it.
- No second editor/document model/serializer or React rewrite.
- No static initial zoom; use the measured-canvas Fit in Window path.
- Never use Fit Canvas to Contents for viewport fitting.
- No automatic document resizing/orientation mutation.
- No loss of prior panel state on immersive toggle.
- No pointer-down edit leaked from a long-press context gesture.
- No duplicated action logic between radial/list renderers.
- No blind copy of third-party stylus implementation; check license, API/version compatibility, and source ownership.
- No WebOS source copied into FireCraft; no host protocol changes before joint agreement and fixtures.
- No weaker CI, lint, tests, security or release gates.
- No platform support claims without exact workflow evidence.
- Do not merge a PR unless explicitly requested.

Begin with wrong-checkout preservation followed by Phase 0 only.
