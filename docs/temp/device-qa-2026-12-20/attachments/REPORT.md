# Attachments: real-device QA (Sandbox app, 10BD8H0UM50004X, 2026-12-20)

Build: `make android-sandbox` from feat/subtasks-attachments, installed, launched with no FATAL.
Screenshots: `shots/` (one per check; names referenced below). Final `logcat | grep FATAL` is clean (0 FATAL EXCEPTION).

## Bugs

### 1. Paste of an image fails on Android: "The file's bytes must be sent as the raw request body" (HIGH)
- Repro: long-press a photo in a Journal Entry, Copy. Open the Journal composer, long-press the field, tap the system "Paste" pill.
- Expected: an `image.jpg` chip attaches.
- Actual: the paste event does fire (answers the dev's open question: WebView does deliver image-only clipboards), and an `image.jpg` chip appears, but it goes straight to the error state with the Rust message "The file's bytes must be sent as the raw request body".
- Cause (from code): `src/lib/ipc/import-bytes.ts` calls `invoke('attachment_import_bytes', bytes, {headers})` and `src-tauri/src/attachments.rs` insists on `InvokeBody::Raw`. On Android the Tauri IPC does not deliver the body as raw (it falls back to the JSON path), so the guard rejects it. Every `importFile` (paste, and any browser-style `File` source) is affected; picked files are fine because they take `attachment_import_path`.
- Screenshot: `shots/BUG-paste-raw-body.jpg`. No crash, nothing stored.

### 2. (Observation, not confirmed as a bug) Shared text is saved when the composer is left with Back
- Share text (`https://example.com/qa-share`) to Mnemora: the composer opens focused with the text (good). Pressing Back/Home afterwards saved it as a Journal Entry (two 21:41 and 21:49 Entries now exist). The brief says the shared content is "unsaved". If Back is meant to discard, this is a bug (low); if Journal always autosaves drafts, it is by design.
- Test data left in Sandbox: those two link Entries.

No other bugs found. Notes on test artefacts: the Camera photo was black (phone face down, no scene); the Sandbox Today list contains duplicate-looking seed Tasks (pre-existing, not from this run).

## Results

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 0 | Rebuild, install, launch, no FATAL | PASS | |
| 1 | Journal Photos (2 images): chips thumbnail, name, size; Entry shows thumbnails; `cache/attach-in` empty after | PASS | j4, j6, j8 (attach-in empty; only an empty `camera` dir) |
| 2 | Camera chip named "Photo 2026-12-20 21.26.55.jpg" | PASS | c5, q1 |
| 3 | File: PDF attaches (738 B); 26 MB file shows "Over 25 MB: not sent" | PASS | f2, k1 |
| 4 | Task Comments: files-only and text+file Comments post; fold shows latest with thumbnails and "Show all"; no square focus ring seen incl. after Send | PASS | t7, t9, e1 |
| 5 | Task notes paperclip attaches at once; strip under notes | PASS | n4, e15f/e15g (widget Edit view) |
| 6 | Tap opens system app (image viewer, PDF with real name `qa-report.pdf`) | PASS | o2, o4 |
| 7a | Long-press menu: Copy / Share / Save to... / Remove | PASS (menu) | m3, w24 |
| 7b | Copy then paste in another app | BLOCKED | no safe target; verified via step 8 instead (copy works: paste event carries the image) |
| 7c | Share opens chooser (cancelled) | PASS | o1 |
| 7d | Save to... into Downloads | PASS | `16276.jpg` appeared in /sdcard/Download (left in place; not one of my pushed files) |
| 7e | Remove then toast Undo restores | PASS | r2, r3 |
| 8 | Paste | FAIL | bug 1 |
| 9 | Edit Comment (remove file, add file, Save); edit Journal Entry (remove one, add one, Save) | PASS | e5, e6, je5 to je7 |
| 10 | Dedupe: same photo on Journal Entry and Task Comment | PASS | unique non-thumb files 4 before and 4 after |
| 11 | Share sheet "Mnemora Sandbox": cold start, running app, 2+ images, plain text | PASS | label says Sandbox; chip(s) open unsaved in composer (chips for qa-photo-a/one/three seen in ui dump); text lands in composer. Chrome not used: text sent via `am start SEND` |
| 12 | Same image shared twice stored once | PASS | count 5 before and 5 after |
| 13 | Widget Task sheet: thumbnails under notes, Comments fold 3 then "+2" | PASS | w16, e15g |
| 14 | Widget Comments sheet: paperclip menu (Photos / Camera / File); files-only and text+file Comment; 25 MB error chip; edit Comment (X a file then Send); tap opens system app; long-press Copy / Share / Save to... / Remove | PASS | w14, w15, w21 to w26 |
| 15 | Widget Edit task: notes paperclip attaches at once | PASS | e15f, e15g |
| 16a | Tap a Sub-task row in the widget sheet opens that Sub-task's sheet | PASS | s16e |
| 16b | Parent crumb opens the parent | PASS | s16f2 |
| 16c | Back from the Sub-task returns to the parent | PASS | s16h |
| 16d | Widget Sub-task quick add says `Added to "Write a cover letter template"` | PASS | s16b |
| 16e | App list: tapping the lower half of a parent's title opens it (does not fold) | PASS | p16 |
| 17 | Repeat 13 with app force-stopped | PASS | f17c, f17d (thumbnails, "+N", fold intact after cold start) |
| D | Normal Comments, Journal Entries, Tasks still work; no FATAL | PASS | logcat clean |

## Cleanup
Pushed files removed from /sdcard/Download (only `16276.jpg`, created by the app's Save to..., remains). Gradle stopped, no leftover processes. Sandbox app left installed.
