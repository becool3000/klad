# Build and validation

Run commands from the repository root. Use the Rust toolchain in `rust-toolchain.toml` and follow the platform setup in [CONTRIBUTING.md](CONTRIBUTING.md).

## Automated checks

| Change | Check |
| --- | --- |
| Code changes | `just lint`, `just test`, and `just audit` before proposing the change upstream. Add focused tests in the owning crate. |
| Startup, visible controls, or menus | `just journeys` and `just sizes`. Check the first paint action, menu access, small windows, and interface scaling. |
| Tools, menu command dispatch, or layer behavior | `just sweep`. Verify that visible commands act or explain why they are unavailable. |
| Undo, bundle following, or canvas state across frames | `just monkey`. Use a few hundred seeds for a history or sync change. |
| Input or rendering performance | Compare `just ui-time` and `just drag-time` with the baseline for the affected flow. Record machine, build, and workload. `just bench` measures engine workloads. |
| Documentation only | Check local links, verify commands against the repo, and read design, decisions, tasks, and changelog together for status consistency. |

For a short editor test loop, use `cargo test -p klad-app <filter>`. The existing headless tests use `egui_kittest`. [The architecture notes](docs/DESIGN.md) describe the editor and live sync. [The upstream engineering guide](CLAUDE.md) has more detail on the harnesses.

## Elegant acceptance

1. Launch the editor with fresh settings, then with existing settings. Verify that the first usable frame has a fitted 1024 × 1024 canvas, size control, primary palette, and menus. Paint immediately with the default brush, then change each swatch and size and paint again.
2. Open saved paint, pixel, and animation drawings. Switch the workspace, open individual panels through menus, and confirm advanced tools still work. Verify that the minimal view preserves each drawing's palette and content.
3. Save a draft, undo and redo pre-save marks, reopen it, and verify later changes save as you paint. Try a cancelled save, existing destination, and write failure. Check that the draft stays editable after each failed or cancelled attempt.
4. Close a pristine draft. For an edited draft, try Save, Discard, and Cancel from File Close, Quit, and the window close button. Verify that cancelling the save dialog also cancels the pending close.
5. Apply a CLI edit to the named drawing while it is open and check that it appears in the editor. Verify that the temporary draft never showed up in recents or the agent handoff.

## Windows interactive checks

- Run one build at a time. A running editor or MCP process can lock its executable. Use another output directory if the user is testing or an agent is using the current build. In Git Bash use `KLAD_TARGET_DIR=target/windows-elegant just compile`. For a direct Cargo build in PowerShell, set `$env:CARGO_TARGET_DIR = 'target/windows-elegant'` and run `cargo build --release -p klad-cli`.
- On a physical tablet, check pressure from light to firm, clean lift, movement outside and back into the canvas, and a palette tap followed immediately by a stroke. Check pointer alignment and menu usability at **100% and 150%** Windows display scaling.
- Record the OS, build ID, tablet and driver, scaling, and steps for any issue. Mark automated or mouse-only checks separately from physical tablet results in [TASKS.md](TASKS.md).
