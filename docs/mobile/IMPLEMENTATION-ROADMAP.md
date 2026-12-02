# Mobile and Adaptive Workspace Implementation Roadmap

## 1. Delivery strategy

Implement the responsive experience in dependency order. Do not polish dozens of mobile controls while input and workspace ownership remain unclear.

This repository is the canonical FireCraft application and the sole implementation target for this work. Extend its existing Rust/egui application in place; do not redirect implementation to the historical aliasfoxkde/FireCraft repository.

No phase may claim completion from compilation alone. Each phase requires automated evidence and, where relevant, browser/physical-device evidence.

## 2. Phase 0 — Current repository audit and baseline

**Goal:** establish the exact current state of this application and a reproducible baseline before changing responsive behavior.

Tasks:
1. Read current `AGENTS.md`, `CLAUDE.md`, root `docs/TASKS.md`, `docs/AUDIT.md`, `docs/architecture.md`, `docs/PROGRESS.md`, and applicable ADRs. Check whether other current handoff/next-step documents exist.
2. Confirm current `main`, this planning branch, and open/merged PRs relevant to workspace, canvas, input, WASM, and PWA.
3. Inspect actual current implementation under `app/src/`; do not assume this package's source snapshot is still exact.
4. Produce an in-repository source/behavior map: app state, workspace composition, canvas/pointer lifecycle, menus, tools, panels, commands, dialogs, native/WASM startup, browser shell, and corresponding tests.
5. Regenerate authoritative tool, panel, menu, and command inventories from source registries; reconcile the 36-tool, 21-panel, and 10-menu snapshot.
6. Run the repository's local CI script and relevant desktop/native, WASM, and browser gates before edits. Record exact SHA, toolchain, environment, commands, results, and limitations.
7. Inspect existing responsive/browser evidence and classify each receipt by scope: layout-only, interaction, complete editing workflow, physical device, or unverified.
8. Inspect ArtCraft WebOS's current registry/package and host contract separately. Record its state and blockers, but do not modify WebOS or invent a protocol in this phase.
9. Update this package's audit where verified source evidence differs. Do not rewrite dated historical audit receipts.

Exit:
- This repository is confirmed as the sole FireCraft implementation target.
- Current source ownership and behavior map is reviewed.
- Tool/panel/menu/command inventories match current source.
- Desktop/native, WASM, and available browser baselines are recorded.
- Risks and gaps are evidence-backed.
- No duplicate editor/document model or cross-repository migration work is introduced.

## 3. Phase 1 — Responsive layout foundation

**Goal:** introduce responsive workspace decisions without changing editing semantics.

Tasks:
1. Add typed profile, resolved-layout and presentation state.
2. Centralize viewport classification.
3. Add input-capability snapshot separate from document/profile data.
4. Build responsive layout policy mapping profile/orientation/presentation to visible UI regions.
5. Measure true canvas rectangle after panels/toolbars are composed.
6. Replace fixed 0.50 initial zoom with first-frame Fit in Window.
7. Preserve manual zoom/pan across ordinary resize and orientation transitions.
8. Add workspace preference persistence scoped per profile.
9. Add tests at existing desktop and new phone/tablet viewport matrix.
10. Verify no document width/height, object bounds, dirty state or serialized output changes when profile changes.

Exit:
- Desktop remains equivalent to baseline.
- Phone/tablet profiles switch predictably.
- Fit in Window is the single fit calculation.
- Responsive state is independent of document state.

## 4. Phase 2 — Phone workspace shell

**Goal:** make phone editing usable before complex gestures.

Tasks:
1. Hide all permanent desktop docks/panel bodies in Phone profile.
2. Add compact top action row.
3. Add tool-family navigation generated from real tool inventory.
4. Add panel navigator/sheet generated from authoritative panel registry.
5. Add compact grouped File menu with safe-viewport scroll area.
6. Adapt dialogs, file browser and command palette to safe viewport/keyboard.
7. Add visible save/dirty state.
8. Add canvas-focused and immersive presentation with exact workspace snapshot restoration.
9. Add one-hand-reachable restore/exit affordance.
10. Verify every existing tool and panel remains reachable.

Exit:
- User can create, open, edit, inspect, save and export on phone profile.
- No permanent dock consumes phone canvas space.
- No command removed from product.
- Immersive mode restores exact previous workspace.

## 5. Phase 3 — Interaction arbitration and canvas navigation

**Goal:** make touch gestures dependable without corrupting edits.

Tasks:
1. Introduce normalized pointer/device data.
2. Add PendingContact/gesture recognizer.
3. Integrate egui multi_touch() for two-finger pan/pinch.
4. Add zoom-at-gesture-center math and property tests.
5. Separate canvas navigation from tool editing.
6. Handle pointercancel, lost capture, unmount and orientation cleanup.
7. Implement pending touch classification; prevent long-press committing brush dot/path node.
8. Add long-press sensitivity preferences.
9. Add explicit radial-menu affordance for users who disable long-press.
10. Test tools that mutate on pointer-down, including Brush, Pencil, Path and selection.

Exit:
- No duplicate/lost pointer events.
- No accidental edit from context-menu invocation.
- Two-finger navigation does not alter document content.
- Interrupted gestures leave no partial undo state.

## 6. Phase 4 — Radial context menu and menu system

**Goal:** deliver the requested default context-menu experience.

Tasks:
1. Extract selection/tool-aware ContextActionModel from current menu branches.
2. Make radial renderer default.
3. Implement Compact/Standard/Advanced detail levels.
4. Implement safe-viewport wheel positioning and size clamping.
5. Implement sector tap/click and reliable dismissal.
6. Add secondary menu level without overcrowded sectors.
7. Implement list renderer using same action model.
8. Add keyboard and accessibility navigation.
9. Group File menu commands and add mobile scrollable presentation.
10. Retain all ten desktop menus and keyboard mnemonics.

Exit:
- Radial and list expose same applicable actions.
- Selection/object context produces correct choices.
- Menu never clips or opens under system UI.
- Important actions have non-gesture route.

## 7. Phase 5 — Tablet experience

**Goal:** produce a distinct professional tablet workspace.

Tasks:
1. Landscape compact dock/tool rail.
2. Portrait canvas-first layout.
3. Contextual Properties drawer/sheet.
4. Panel pinning/last panel restore.
5. Orientation transition handling.
6. Tablet touch target and stylus affordances.
7. Multi-document navigation at tablet widths.
8. Validate compact/expanded density.

Exit:
- Portrait and landscape support core editing workflows.
- Panels do not overlap canvas or become unreachable.
- User can return to prior panel/canvas state.

## 8. Phase 6 — Stylus, brush and text entry

**Goal:** make creative input reliable on supported pen-capable devices.

Tasks:
1. Add browser PointerEvent adapter where required.
2. Normalize pressure, tilt, twist, pointer identity and timestamps.
3. Process coalesced samples when supported.
4. Separate sampling/stabilization from brush rasterization.
5. Implement pressure curves and brush mapping.
6. Add pen/touch priority and configurable palm mitigation.
7. Make each completed stroke one undoable transaction.
8. Validate mobile text editor behavior.
9. Add DOM-backed text overlay only if current egui path fails IME/selection requirements.
10. Preserve mouse/finger fallback.

Exit:
- Physical pen workflows tested on each claimed device.
- Pressure behaves predictably and falls back cleanly.
- Mobile text works with real on-screen keyboard and composition input.

## 9. Phase 7 — PWA and browser lifecycle

**Goal:** provide installable, offline-capable app shell.

Tasks:
1. Add web app manifest, icons and install metadata.
2. Use standalone display mode and any orientation.
3. Implement safe-area and visual viewport measurement.
4. Add service worker with atomic, release-versioned app-shell cache.
5. Verify WASM streaming MIME and fallback behavior.
6. Add update notification and safe activation.
7. Add local recovery snapshots and quota/error reporting.
8. Validate cold offline launch after cache population.
9. Test suspend/resume, tab eviction and update during dirty document.
10. Do not introduce cloud/account dependency.

Exit:
- Install, offline launch, resume, update and recovery work on claimed browsers.
- No mixed-release JS/WASM assets.
- Failed storage does not falsely report saved document.

## 10. Phase 8 — WebOS integration

**Goal:** run same responsive editor inside separate WebOS host.

Tasks:
1. Audit current WebOS FireCraft registry version and deployed WASM digest.
2. Map host iframe storage and FireCraft RPC contract.
3. Compare existing host contract with experiment's proposed MessagePort protocol.
4. Agree versioned, capability-scoped contract with WebOS.
5. Implement client/host compatibility fixtures in both repositories.
6. Test file open/import/save/export, app storage, recovery and lifecycle.
7. Update WebOS package pin only after published exact-build verification.
8. Test phone WebOS app window and desktop window separately.

Exit:
- WebOS uses published FireCraft package passing joint contract.
- Standalone FireCraft remains independent.
- No duplicate WebOS shell or storage implementation in FireCraft.

## 11. Phase 9 — Certification and performance

**Goal:** make only claims supported by evidence.

Tasks:
1. Run full viewport matrix.
2. Run editing workflow tests on supported Android/iOS browser families.
3. Run tablet portrait/landscape and stylus suites.
4. Run accessibility/focus/target-size checks.
5. Measure startup, steady-state frame time, memory, document open/save and large-canvas behavior.
6. Test low-memory and background/suspend conditions.
7. Capture exact release source SHA and browser/device/browser version in receipts.
8. Update docs, public feature claims and release notes with measured support.

Exit:
- Each claimed platform/profile has completed scenario suite.
- Performance has recorded measurements and limitations.
- Documentation and release claims match evidence.

## 12. Sequencing rules

- Do not start all phases concurrently.
- Do not polish radial animation before action semantics and gesture arbitration are correct.
- Do not build stylus UI before verifying browser event data and brush-engine requirements.
- Do not build PWA cache logic before release artifact identity/update lifecycle are known.
- Do not update WebOS package pins before joint compatibility tests pass.
- Do not start native Android/iOS as a substitute for PWA work.
- Each code phase is decomposed into small PRs with narrow regression tests and updated task records.
