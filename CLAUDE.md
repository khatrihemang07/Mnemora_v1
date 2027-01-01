## Agent skills

### Issue tracker

Issues are tracked in GitHub Issues for this repo (via the `gh` CLI). See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-label vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` + `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Coding standards

Follow [docs/engineering/standards.md](docs/engineering/standards.md) on every change, without being asked. It covers structure, naming, errors, logging, testing, performance and how to add a Module.

## UI system

All UI decisions and the Component inventory are in [docs/design/ui-system.md](docs/design/ui-system.md); the visual reference is `docs/design/ui-pitch.html`. Use tokens and `src/lib/ui` Components only, and never import `bits-ui` outside `src/lib/ui`.

## Resource constraints

The dev machine is an 8 GB Mac with limited disk.

- No language servers: no Serena tools, no rust-analyzer. Use Read, Grep, Edit and Bash.
- One heavy step at a time across all sessions and repos. Build and test only through `make` or `./scripts/with-env.sh cargo …`, which wait their turn. Why: `docs/engineering/building.md`.
- Subagents build and test, each in its own worktree when they build side by side; the main session briefs, reviews and integrates. They use the session's model unless the user names another.
- Use the Mac as fully as is safe: run light work (reading, editing, reviews, device checks) side by side. Heavy steps queue by themselves.
- Test what you changed while working; run `make verify` once before merging.
- Release with `make release` in the main folder after merging: `docs/releasing.md`. Never delete that folder's `target/`; free disk with `make trim YES=1`.
- Worktrees: `wt switch --create <branch>`, never `git worktree add`. Remove them once merged, never with unsaved work.
- Run `cargo tauri dev` or install on the phone only when asked. At most one `pnpm dev`.
- No browsers or emulators. Kill every process you start (`pgrep -fl vite`), and leave other projects' processes alone.
- No dependency changes without a stated need; pin exact versions.

## Key commands

`make dev` | `make sandbox` | `make verify` | `make release` | `make fmt` | `make bindings`. See `README.md` for the full table.
