# Project conventions

Klad Elegant uses Klad's Rust workspace and standard Rust naming. Use `snake_case` for files, modules, functions, and fields, `PascalCase` for types and traits, and `SCREAMING_SNAKE_CASE` for constants.

| Path | Responsibility |
| --- | --- |
| `crates/app` | Desktop shell, menus, workspace, scene interaction, native input, and editor journeys. |
| `crates/core` | Document model, IDs, bundle storage, operations, history, and migration. |
| `crates/brush` | Brush behavior, tile storage, and stroke replay. |
| `crates/render` | Deterministic compositing, Skia rasterization, and export rendering. |
| `crates/cli` | The `klad` and `klad-editor` binaries and generated CLI reference. |
| `crates/client`, `crates/mcp` | CLI-backed Rust client and external agent interface. |

## Editor and drawing boundaries

- Keep workspace and launch policy in the desktop app. Use the shared command definitions for native menus, in-window menus, and keyboard shortcuts.
- Keep paint coordinates in canvas space and use the existing view mapping for pointer input. Check menus, dialogs, overlays, and window scaling when changing hit targets near the canvas.
- Apply document edits through the scene and bundle APIs so writes pick up external changes and keep history consistent. Keep editable stroke data and stable addresses across save and reopen.
- Keep native input callbacks and the paint path responsive. Use the existing background work paths for expensive rendering, export, and file operations.
- Preserve deterministic results in `core`, `brush`, and `render`. Use existing deterministic math and seeded randomness. Report any intentional sample hash change.
- Give shared editing features an editor and CLI form. Keep desktop-only view and interaction changes in the editor and retain the CLI's batch and inspection tools.

## Reviewable changes

- Reuse existing code paths. Use names and small functions to explain the code. Follow Klad's `// TODO:` convention for code comments.
- Cover new behavior in its owning crate. Follow [TESTING.md](TESTING.md) for journey, layout, command, and history checks.
- Retain existing drawing compatibility. Any future format change needs a version bump, migration, and reference update. Regenerate [the CLI reference](docs/cli.md) with `just reference` when command help changes.
- Use permissively licensed dependencies under Klad's existing policy. Run the notices and audit checks for dependency changes. Keep build outputs, generated samples, and personal drawings out of version control.
- Keep the engineering reference in [docs/DESIGN.md](docs/DESIGN.md). Put Elegant's product intent in [DESIGN.md](DESIGN.md). When editing a file under `docs/`, update its `_Last updated:_` line. Keep user guides short and use the actual menu labels.
