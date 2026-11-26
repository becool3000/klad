# Decision log

These decisions apply to the Klad Elegant experiment on `codex/klad-elegant`. **Accepted** records an agreed direction. Implementation and verification live in [TASKS.md](TASKS.md).

| ID | Status | Decision | Rationale |
| --- | --- | --- | --- |
| E01 | Accepted | Launch on a paint-ready, untitled 1024 × 1024 canvas. Start with one paint layer, a round ink brush at 12 px, and red selected from red, yellow, and blue. | The first canvas press should be able to make a mark. The baseline walkthrough exposed uncertainty about what to do after the initial interaction. |
| E02 | Accepted | Start every drawing in the minimal workspace. Keep the full menus and let people reveal individual panels or toggle Full Workspace. | A painter can start or resume with a clear canvas and call up tools as the work requires them. |
| E03 | Accepted | Keep existing drawing content and use its own palette when present. Use the primaries as a paint-document fallback and respect pixel documents' indexed palettes. | Opening a drawing should preserve its colour and layer choices. |
| E04 | Accepted | Work in a temporary drawing bundle until first Save. Ask for a name and location, preserve history through the handoff, then save edits as they happen. | An artist can try a mark before choosing where the project belongs. The normal bundle engine can still handle painting, undo, and edits. |
| E05 | Accepted | Ask Save, Discard, or Cancel when closing an edited untitled drawing. Close a pristine draft directly. | Protect work when an artist tries to leave and keep an empty session easy to dismiss. |
| E06 | Accepted | Keep CLI and MCP capabilities available in external tools. Share named drawings through the existing bundle and live sync. | Human painting and agent work each retain their own interface and can meet on the same drawing. |
| E07 | Accepted | Carry over the design, decision, task, convention, and validation workflow. Use Klad's own implementation, tests, and contribution rules. | Keep product intent, implementation status, and proof easy to find as the experiment changes. |

Add a row when a consequential choice settles. When a decision changes, mark the old row **Superseded** and link the replacement by ID.
