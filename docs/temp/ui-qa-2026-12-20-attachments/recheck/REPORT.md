# Attachments UI recheck, 2026-12-20 (commit dc8adb4f)

Setup: `pnpm dev` (mock backend, port 47821), ego-browser, window at left=1920 on the built-in display (not the BenQ), Dark Reader on. Desktop 1280x715; phone 390x844 with touch emulation (CDP touch events). Test files in `/private/tmp/claude-501/qa-files/`. Console errors were captured with an in-page hook (console.error, window error, unhandledrejection), installed before every load. Vite and the browser space were closed at the end.

## Result: all 9 checks PASS, no new bugs. B1 to B4 from the first report are fixed.

| # | Check | Result | Screenshots / notes |
|---|---|---|---|
| 1 | Phone Comments sheet: opens with no console errors (hook armed, 0 errors the whole run) | PASS | `p02-comments-sheet-open.jpg` |
| 1 | Typing persists | PASS | `p03-typed.jpg` (draft stays in the box) |
| 1 | Post text only | PASS | `p03b-after-send1.jpg` |
| 1 | Post text + files; chips show, then clear | PASS | `p05-text-plus-files-pending.jpg`, `p06-after-send-with-files.jpg` |
| 1 | Post files only; chips clear | PASS | `p06b-files-only-after.jpg`, `p07-after-files-only.jpg` |
| 2 | Journal desktop: Enter saves, chips clear, Entry shows the files | PASS | `d04-journal-pending.jpg`, `d06-after-enter.jpg` |
| 2 | Journal desktop: check button | PASS | `d07-after-check.jpg` |
| 2 | Journal phone: check button, chips clear | PASS | `p15b-journal-pending.jpg`, `p15c-journal-after-check.jpg` |
| 2 | Journal phone: Cmd+Enter, chips clear (plain Return is a new line on a phone, by design) | PASS | `p17a-after-cmd-enter.jpg`, `p18a-entry-editor-open.jpg` (Entry shows the file) |
| 3 | Phone: attach menu in an open Entry editor, tap outside: menu closes, editor stays open | PASS | `p19a-edit-attach-menu.jpg`, `p19b-after-outside-tap.jpg` |
| 4 | Desktop Comment edit: add + remove files, click elsewhere: saves | PASS | `d16-comment-edit.jpg`, `d17-edit-changed.jpg`, `d18-after-blur.jpg` |
| 4 | Desktop: edit again (remove one, add one), close Task sheet: saved on reopen | PASS | `d19-closed-with-edit.jpg`, `d20-reopened.jpg` |
| 4 | Desktop: Esc cancels the edit (the Task sheet stays open, files unchanged) | PASS | `d21-esc.jpg` |
| 4 | Phone Comments sheet: remove + add in an edit, close the sheet: saved on reopen | PASS | `p14a-edit-open.jpg`, `p14b-edit-changed.jpg`, `p14d-reopened.jpg` |
| 5 | Drag over the Journal composer shows a visible outline (fill plus dashed border) | PASS | `d08-dragover.jpg`; dropping attaches the file |
| 6 | Same file twice: toast "Already attached" | PASS | desktop `d05-duplicate-toast.jpg` (toast visible in `d06-after-enter.jpg`); phone `p08-many-pending.jpg`. The check is by content: `doc1.pdf` and `notes.txt` are byte-identical and were refused as duplicates |
| 7 | Phone: 10+ pending files: chip strip capped at about 2 rows (max-h 104px), scrolls (scrollHeight 328), text box stays visible | PASS | `p08-many-pending.jpg`, `p13a-12-pending.jpg`. The over-25 MB file was refused as before |
| 8 | `__attachmentsMock.arrive(sha)` clears the cloud badge live, same URL, no navigation | PASS | `d02-journal.jpg` (badge), `d03-after-arrive.jpg` |
| 9 | Menu, Copy on a seeded PNG: toast "Copied"; Cmd+V into the composer attaches it (as `image.jpg`) | PASS | `d11-file-menu.jpg`, `d12`-style toast in `d13-pasted-copy.jpg` |

Regression pass, all PASS (desktop):
- Cmd+V of a real PNG clipboard (osascript) attaches `image.jpg` with no junk text; plain-text paste still pastes text (`d14-regress-paste.jpg`).
- Remove then Undo restores the file (`d22-removed-undo.jpg`).
- Copy a whole Comment, paste into the Comment box: text plus all three files re-attached (`d23-copy-comment-paste.jpg`).
- Three sends in a row with files from the desktop Task Comments box all post and clear the chips.

## Notes (no bugs)
- A scare during testing: on the phone, a second Send in the same Comments sheet looked ignored. It was my test script's scrollIntoView before the tap, which moved the composer. With a plain tap at the button, it posts. Not an app bug.
- Each emulation reset (new test round) closes the phone sheets and editors; this is a viewport change, not an app issue.
- Not covered: real phone and real Finder behaviours (Show in Finder, Save to), Light theme (Dark Reader), phone Cmd+V of an image and Undo (tested desktop only).

## Housekeeping
Vite stopped (`pgrep -fl vite` empty), ego-browser space "mnemora attach recheck" closed, no app code edited, files written only under this folder (plus scratch in `/private/tmp/claude-501/`). The macOS clipboard was overwritten with a test PNG.
