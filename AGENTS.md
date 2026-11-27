# Working on Klad Elegant

- Read [DESIGN.md](DESIGN.md) and [TASKS.md](TASKS.md) before changing the branch. Check [DECISIONS.md](DECISIONS.md) for settled choices, [CONVENTIONS.md](CONVENTIONS.md) for implementation rules, and [TESTING.md](TESTING.md) for verification.
- Take the next requested task in a small, reviewable slice. Treat [ROADMAP.md](ROADMAP.md) as a list of milestones and possibilities. Raise changes to settled product or architecture decisions with the user.
- Keep the first interaction on the canvas. Give painting and external agent work their existing native interfaces. Add desktop controls where the task calls for them and keep advanced capabilities reachable through the menus.
- Protect pen responsiveness, editable strokes, deterministic rendering, and shared drawing integrity. Work through Klad's existing scene, history, and bundle interfaces.
- Run one build at a time. On Windows, use a separate target directory when the usual executable is open in the editor or held by an agent session.
- Verify the slice before checking it off. Record automated results and any hands-on checks still due in [TASKS.md](TASKS.md). Update [DECISIONS.md](DECISIONS.md) when a choice settles and [CHANGELOG.md](CHANGELOG.md) when behavior ships or another notable branch change lands.
- Commit each verified slice and push it to the tracked Elegant branch on the GitHub fork.
