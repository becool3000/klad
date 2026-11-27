# Current tasks

**Status.** The release-candidate baseline was opened on Windows from `6a15498`. The instant canvas, first-save flow, and compact workspace are implemented on `codex/klad-elegant`. Native Windows verification is in progress.

## Baseline and setup

- [x] Create the experimental branch from the release candidate and open its welcome flow in a fresh profile.
- [x] Record the painter's baseline feedback. The intro was appealing and the next action after the first interaction was unclear.
- [x] Settle the target design, saved-drawing behavior, and close prompt. Capture the working docs and acceptance checks.
- [x] Verify the documentation setup against the checkout. Check local links and anchors, recipe names, and the docs-only diff.
- [x] Create the personal GitHub fork and set its Elegant branch as the tracking remote.

## Next work

- [x] **Instant canvas.** Launch the editor with a temporary untitled 1024 × 1024 drawing, fitted warm paper, one active paint layer, and the round 12 px ink brush ready. Route **File > New** and pathless `klad open` through the same startup. Keep custom new drawings and explicit file open available.
- [x] **Minimal workspace.** Render the three primary swatches and brush size control. Start new and existing drawings with the full menus and minimal chrome. Add menu routes to the full workspace, individual panels, jobs, and document switching. Respect palettes in existing drawings.
- [x] **First save and close.** Ask for a name and location, publish a normal bundle, and switch paths while preserving history and live sync. Handle cancel, collision, and write failure. Prompt on close or quit for edited drafts and discard pristine drafts directly.
- [ ] **Automated verification.** Cover startup and first stroke, workspace and menus, persistence and close, existing paint/pixel/animation drawings, and CLI edits followed by the editor. Run the applicable checks in [TESTING.md](TESTING.md).
- [ ] **Windows hands-on pass.** Relaunch from a fresh profile, paint with mouse and pen, try the first save, and record the next point of friction. Check Windows Ink pressure and lift at 100% and 150% display scaling.

## Record each verified slice

Add a short result with the build or commit, the scenario or command, and what happened. Check a task off when its implementation and applicable verification are complete. Keep hands-on checks open until someone runs them.

- Untitled drawing slice. Windows release compilation checked the app and CLI. Headless tests passed for startup and pristine-draft replacement, first save with undo and redo across the bundle handoff, collision and write-failure recovery, and close prompt cancellation and discard.
- Compact workspace slice. All six focused Elegant tests passed on Windows. The tests cover painting immediately in the editor, changing to blue, revealing panels, starting an existing animation in the compact layout, and cancelling Save As during Quit with a draft parked.
