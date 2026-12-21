# Mac QA, fix/followups-v0235, 2026-12-21

## Bugs
None found. Nothing could be exercised, because every input route is blocked (see Blocker).

## Blocker
This session has no Accessibility permission. Evidence:
- `AXIsProcessTrusted()` returns false, both directly and under `sudo launchctl asuser`.
- `osascript` / System Events: "osascript is not allowed assistive access (-1728)".
- `cliclick m:2500,500` prints "Accessibility privileges not enabled". A CGEvent mouse move posted through the HID tap and the session tap did not move the cursor (it stayed at 873,976), so synthesized mouse events are dropped. Drag and keyboard synthesis cannot work.
- The ssh-gui-access note says `sshd-keygen-wrapper` has the grants. This session runs in tmux (TERM_PROGRAM=tmux) and does not inherit them.
- Per the rules I did not open System Settings or change permissions.

## What did run
- `make sandbox` equivalent (`scripts/with-env.sh node scripts/dev.mjs --sandbox --mac`, no TTY). It built cleanly (the log shows tauri-plugin-drag compiled), and the app started: env=sandbox, v0.2.34, DB ready, sync listening on 47311.
- PID 25167, path `.../target/debug/mnemora-app`, window title "Mnemora Sandbox" (found via CGWindowList).
- The window sat at x=1940, y=29 (1280x803), inside the built-in "Color LCD" bounds (x 1920..3200). I never moved it. Screenshot: `sandbox-home-builtin-display.jpg`.
- Sandbox log `mnemora.2026-12-21.log`: 0 lines matching panic/ERROR (checked at start-up only, with no interaction).

## Results
| # | Check | Result |
|---|-------|--------|
| 1 | Drag-out PNG and PDF to Finder (cmp, name, drag image) | BLOCKED: no Accessibility, synthesized drag events dropped |
| 2 | Drag-in from Finder, drop outline, drop outside ignored | BLOCKED: same |
| 3 | Click opens, right-click menu, <24 px wobble, no-local-copy not draggable | BLOCKED: same |
| 4 | Edit menu has Paste and Match Style, shift-cmd-V plain text, Finder files attach | BLOCKED: same (cannot click the menu or send keys) |
| 5 | Regression: cmd-V PNG, text paste, copy image, Save to, .command, sub-task cascade and Undo, task drag-reorder | BLOCKED: same |
| 6 | Sandbox log has no panics | PASS for start-up only (no interaction happened) |
| - | Build and launch of the Sandbox on branch | PASS |

## Cleanup
- Sandbox app (PID 25167), dev.mjs (25029), with-env.sh (25026) and its Vite (25069, port 47821) were quit or killed by PID. Nothing remains on 47821 and no target/debug process remains.
- I put no test files on the Desktop or in Finder and did not touch the clipboard.
- The other session's Vite on port 1441 (PIDs 4256/4259) was no longer running when I finished. I did not kill it (I only signalled my own PIDs), so it exited on its own.
- Scratch binaries and logs are in the session scratchpad only.

## To unblock
Run this brief from a session whose process chain has Accessibility, for example the SSH session with `sshd-keygen-wrapper`, or a terminal app the user has granted. Then `cliclick` or CGEvent will work.
