# Decision log

The E decisions record the Klad Elegant experiment on `codex/klad-elegant`. The H decisions apply to the Humanoid 2D experiment on `codex/klad-humanoid-2d`. **Accepted** records an agreed direction. Implementation and verification live in [TASKS.md](TASKS.md).

| ID | Status | Decision | Rationale |
| --- | --- | --- | --- |
| E01 | Accepted | Launch on a paint-ready, untitled 1024 × 1024 canvas. Start with one paint layer, a round ink brush at 12 px, and red selected from red, yellow, and blue. | The first canvas press should be able to make a mark. The baseline walkthrough exposed uncertainty about what to do after the initial interaction. |
| E02 | Accepted | Start every drawing in the minimal workspace. Keep the full menus and let people reveal individual panels or toggle Full Workspace. | A painter can start or resume with a clear canvas and call up tools as the work requires them. |
| E03 | Accepted | Keep existing drawing content and use its own palette when present. Use the primaries as a paint-document fallback and respect pixel documents' indexed palettes. | Opening a drawing should preserve its colour and layer choices. |
| E04 | Accepted | Work in a temporary drawing bundle until first Save. Ask for a name and location, preserve history through the handoff, then save edits as they happen. | An artist can try a mark before choosing where the project belongs. The normal bundle engine can still handle painting, undo, and edits. |
| E05 | Accepted | Ask Save, Discard, or Cancel when closing an edited untitled drawing. Close a pristine draft directly. | Protect work when an artist tries to leave and keep an empty session easy to dismiss. |
| E06 | Accepted | Keep CLI and MCP capabilities available in external tools. Share named drawings through the existing bundle and live sync. | Human painting and agent work each retain their own interface and can meet on the same drawing. |
| E07 | Accepted | Carry over the design, decision, task, convention, and validation workflow. Use Klad's own implementation, tests, and contribution rules. | Keep product intent, implementation status, and proof easy to find as the experiment changes. |
| H01 | Accepted | Keep the Humanoid branch focused on hand drawn humanoid animation and move one small slice at a time. | Keep the experiment easy to steer and review. |
| H02 | Accepted | Read MicroMacro artwork and Unity animation sources directly, and keep imported personal art local. Never write generated results into the Unity project. | Experiment against the actual rig workflow without creating copies or changing source assets. |
| H03 | Accepted | Open a local `scratch/humanoid/Bee.klad` on launch when present, or use `KLAD_HUMANOID_DRAWING` for another animation. Keep the instant canvas as fallback. | Let the focused experiment start with a working character while preserving the existing empty startup when no local character is available. |
| H04 | Accepted | Show the timeline in the compact workspace for multi-frame drawings. | Keep the first animation action visible without adding another workflow. |

Add a row when a consequential choice settles. When a decision changes, mark the old row **Superseded** and link the replacement by ID.
