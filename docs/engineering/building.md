# Building and testing fast

The dev machine is an 8 GB M2, often shared by several sessions in several repos. This repo uses the same setup as Talaria. Why each rule exists, with the measurements behind it, is in [Talaria's `docs/building.md`](https://github.com/khatrihemang07/Talaria/blob/main/docs/building.md).

## What holds

- **One heavy step at a time on the whole Mac.** `scripts/with-env.sh` takes `~/Library/Caches/heavy-step.lock` before cargo builds, checks and tests, Gradle, Vitest and svelte-check. Those that wait run in the order they came. It says who holds it and frees it however it ends. The holder uses 8 cargo jobs, everything else 2. `make dev` and `cargo run` do not wait.
- **`make verify` is every check.** The Rust tests (`scripts/run_rust_tests.py`: six test programs at a time, longest first), then Vitest, then the lint steps side by side, then the script tests if scripts changed. A test that fails is run once more alone and always named. One that keeps needing this is a test to repair. Logs are in `target/verify/`.
- **A new worktree reuses the main folder's `target/`** (`.config/wt.toml`, `.worktreeinclude`). `scripts/keep-dates.sh` gives unchanged files the main folder's dates, so cargo does not compile them again. Some keep a new date, because what was built from them names the main folder. Among them is Rust that includes a fixture from `src/lib/ipc/fixtures`, so the crates with such fixtures, and those that depend on them, compile again in a new worktree.
- **`make trim`** shows old builds of our own crates and other output that can go; `make trim YES=1` deletes it.

## Do not

- Run the two test suites side by side, even in one session.
- Share one `target/` between worktrees.
- Blame the code for a test that failed under load without running it alone.

## Figures

This repo before this setup, on 31 Dec 2026, from an empty `target/` with 2 cargo jobs:

| Step | Time |
|---|---|
| `make test` (of which `cargo test` compiled for 154 s) | 416 s |
| `make lint` | 91 s |
| Mac app | 291 s |
| Phone app | 297 s |

The interface tests are short, so they were set as in Talaria (threads, 4 workers) and not tuned further.

The gains below were measured in **Talaria, not in this repo**, on 30 and 31 Dec 2026.

| Talaria | Before | After |
|---|---|---|
| First test compile in a new worktree | about 50 s | 13 s |
| Rust tests | 162 s, one program after another | 47 s, six at a time |
| Every check | 374 s, both suites side by side | 159 s, in turn |
