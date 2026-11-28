# Klad Humanoid 2D

Klad Humanoid 2D is a lean branch experiment for hand drawn humanoid animation. Keep the full Klad drawing engine and agent interfaces under the hood; put the character and its animation in front when local source artwork is available.

**First experiment.** Open Bee's layered MicroMacro artwork and one Unity Walk animation in Klad. Show the animation timeline on open and make a single joint easy to adjust. Keep the original source files and imported personal artwork local.

## Working rules

- Work on one character and one motion at a time. Prefer existing Klad scene, history, layered PSD, and timeline interfaces.
- Keep the full menus and CLI/MCP tools. Painting stays native to the canvas; agent work stays on the existing agent interfaces.
- Read MicroMacro artwork and animation sources directly. Never write generated changes into Unity or the source project.
- Keep changes small. Skip builds and tests during this experiment. Commit and push each slice to the personal fork branch, and record manual checks still due.

See [DECISIONS.md](DECISIONS.md) for settled choices and [TASKS.md](TASKS.md) for the active slice and manual checks.
