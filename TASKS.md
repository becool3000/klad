# Current tasks

**Status.** The instant canvas, first-save flow, and compact workspace are implemented and pushed on `codex/klad-elegant`. Windows mouse, CLI, and focused automated checks passed. The broader Windows suite and physical tablet checks have follow-up.

**Humanoid experiment.** `codex/klad-humanoid-2d` is a small, private workflow experiment for one MicroMacro character and one Unity animation curve. Builds and tests are intentionally skipped. Artwork stays local under ignored `scratch/humanoid/`.

## Baseline and setup

- [x] Create the experimental branch from the release candidate and open its welcome flow in a fresh profile.
- [x] Record the painter's baseline feedback. The intro was appealing and the next action after the first interaction was unclear.
- [x] Settle the target design, saved-drawing behavior, and close prompt. Capture the working docs and acceptance checks.
- [x] Verify the documentation setup against the checkout. Check local links and anchors, recipe names, and the docs-only diff.
- [x] Create the personal GitHub fork and set its Elegant branch as the tracking remote.

## Next work

- [x] Import Bee's layered PSD as an editable Klad drawing. Keep the source artwork and imported drawing local.
- [x] Pull the Unity Walk forearm rotation curve onto the forearm, coat, and hand image nodes with a shared pivot. This is a rough curve transfer; the pivot and parent motion still need a hands-on review.
- [x] Open Bee directly when the local file is available, and show the timeline for animated documents.
- [ ] Adjust one forearm key on the canvas and compare the result with Unity.
- [ ] Hands-on review: verify the pose and pivot against Unity, and decide the next small edit.

- [x] **Instant canvas.** Launch the editor with a temporary untitled 1024 × 1024 drawing, fitted warm paper, one active paint layer, and the round 12 px ink brush ready. Route **File > New** and pathless `klad open` through the same startup. Keep custom new drawings and explicit file open available.
- [x] **Minimal workspace.** Render the three primary swatches and brush size control. Start new and existing drawings with the full menus and minimal chrome. Add menu routes to the full workspace, individual panels, jobs, and document switching. Respect palettes in existing drawings.
- [x] **First save and close.** Ask for a name and location, publish a normal bundle, and switch paths while preserving history and live sync. Handle cancel, collision, and write failure. Prompt on close or quit for edited drafts and discard pristine drafts directly.
- [x] **Focused automated verification.** Cover startup and first stroke, workspace and menus, first save and close, and external updates to a newly saved drawing. Run laptop layout checks at 100% and 150% interface scale.
- [x] **Windows mouse smoke.** Launch from a fresh profile and paint on the native canvas using the primary palette.
- [ ] **Broader Windows verification.** Investigate the nine other failures reported by the full editor suite.
- [ ] **Physical tablet pass.** Verify Windows Ink pressure and lift at 100% and 150% display scaling, try the first save, and record the next point of friction.

## Record each verified slice

Add a short result with the build or commit, the scenario or command, and what happened. Check a task off when its implementation and applicable verification are complete. Keep hands-on checks open until someone runs them.

- Untitled drawing slice. Windows release compilation checked the app and CLI. Headless tests passed for startup and pristine-draft replacement, first save with undo and redo across the bundle handoff, collision and write-failure recovery, and close prompt cancellation and discard.
- Compact workspace slice. All six focused Elegant tests passed on Windows. The tests cover painting immediately in the editor, changing to blue, revealing panels, starting an existing animation in the compact layout, and cancelling Save As during Quit with a draft parked.
- Native Windows smoke at `f542c11`. A fresh profile opened directly on fitted paper with the palette and 12 px brush. Mouse strokes in two colours were visible. The CLI created, painted, and rendered a drawing, its generated reference matched the checked-in copy, and the MCP server initialized and listed its seven tools. Both laptop layout checks passed.
- The full Windows editor suite reported 355 passing, 10 failing, and 37 ignored. One failure exposed an untitled-folder cleanup race. Live watching now starts on first Save, and the focused tests verify cleanup and external changes after saving. All six passed in the retest and in three repeat runs. Nine other full-suite failures remain open, including Windows path assertions, a subprocess fixture, and editor journeys.
- Humanoid artwork slice `1d35ada`. Imported MicroMacro's `Bee-RIG.psd` with the existing Klad CLI. The output is local and ignored.
- Humanoid Walk slice `b6d5e3a`. Read Bee's Unity Walk forearm Euler keys and applied five rotation keys to three image nodes with one pivot. No build or tests run. Pose, pivot, and hierarchy need hands-on review.
- Humanoid launch slice. Pending commit. Pathless startup prefers the local Bee drawing or `KLAD_HUMANOID_DRAWING`; animated documents show the timeline in the compact workspace. No build or tests run; visual launch and an on-canvas key edit remain to be checked.
