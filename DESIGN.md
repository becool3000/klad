# Klad Elegant

Klad Elegant is an experimental desktop workspace for painters who want to open Klad and make a mark immediately. It keeps Klad's editable painting and animation tools available through the full menus. Agents use the same drawing engine through the existing CLI and MCP.

**Baseline.** The release candidate started with a welcome and First Steps. In the walkthrough, the intro felt good and the next action after the first interaction was hard to find. Elegant starts on the canvas so the first interaction is painting.

## First frame

- Launch directly into an untitled **1024 × 1024** document with warm paper and one paint layer. Fit the canvas in the window. Start with Klad's round ink brush at **12 px** and **red** selected.
- Show the full menu bar and one compact row for **red, yellow, blue, and brush size**. Swatches have a visible selection and keyboard focus. Size uses the existing range and shortcuts.
- The first canvas press can paint. Onboarding remains available from **Help**. Agent setup remains in **File**.

## Workspace and menus

- **File > New** opens the same default untitled drawing. **File > New with Options…** opens the existing custom-document flow.
- Use the same minimal layout for saved drawings and retain their dimensions, content, and tools. Show the drawing's palette when it has one. Paint documents without a palette use the primary swatches. Pixel documents use their indexed palette.
- Start with the tool strip, dock, timeline, status bar, and drawing tabs closed. Open panels individually from **Window** or toggle **Full Workspace** for the familiar layout. Keep tool settings, job controls, and document switching reachable through the menus.
- A successful open replaces a pristine startup drawing. An edited draft remains available through the Window menu.

## First save and close

- Back each draft with an app-owned temporary `.klad` bundle and route edits through the existing scene and history. Keep its temporary path out of recents and agent handoff.
- First **Save** opens a **Save As** dialog for a name and location. Start in the configured drawings folder. Publish an ordinary `.klad` bundle, preserve strokes, assets, and undo history, and rebind the editor and file watcher to the saved path. A collision, failed write, or cancellation leaves the draft open. The saved path can then be copied from **File**, and later edits save as they happen.
- Ask **Save**, **Discard**, or **Cancel** when an edited draft would close, including on Quit or window close. Close a pristine draft directly. **File > Close** on the last drawing returns to a fresh canvas. **Quit** exits.

## Engine and agent work

Keep the existing rendering, editing, and bundle formats. `klad open` without a path uses the new launch experience. Opening a named drawing, all editing commands, and MCP stay on the same interfaces. A saved drawing can be edited from the CLI or agent app and watched in the editor, with the same addresses and history.

See [docs/DESIGN.md](docs/DESIGN.md) for the underlying Klad architecture, [DECISIONS.md](DECISIONS.md) for rationale, and [TASKS.md](TASKS.md) for implementation order.
