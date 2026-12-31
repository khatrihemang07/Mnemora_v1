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

Measured on 31 Dec 2026. Before: a new worktree without compiled code, 2 cargo jobs. Now: a new worktree with a one-line change in `crates/todo`.

| Step | Before | Now |
|---|---|---|
| Rust and interface tests | 416 s | 121 s, every check |
| Lint | 91 s | in the line above |
| Mac app | 291 s | 45 s |

The libraries the tests lean on are optimised in the dev profile (`Cargo.toml`), SQLite above all: the slowest test program went from 155 s to 88 s. Two of its tests simulate three devices that sync, and take most of that.
