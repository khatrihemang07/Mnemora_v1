# Final device QA: phone re-check and Mac<->phone file sync (2026-12-20)

Build: feat/subtasks-attachments at 417bb90e. `make android-sandbox` built and installed, Gradle stopped, then `make sandbox --mac` (PID 41882, path target/debug, window "Mnemora Sandbox", moved onto the built-in display; the BenQ was never used). Screenshots in `shots/` (a/b/c... phone, m* Mac). Zero FATAL in logcat throughout.

## Bugs (most severe first)

### 1. Pasting a copied image attachment fails: "That file is empty" (HIGH)
- Repro: Journal composer, long-press `16276.jpg` (a stored image) in an Entry, Copy; open the Journal composer (and, separately, a Task Comment composer), long-press the field, Paste.
- Expected: image attaches (88298c83 fix). Actual: a chip `image.jpg` appears, then the error "That file is empty" (this build). No crash. The old "raw request body" error is gone (the base64 route is used), but the bytes arrive empty, so paste of a copied image still does not work on Android.
- Cause lead: the pasted File's bytes are empty at the base64 step (`attachment_import_base64`, or the clipboard `File` read as 0 bytes). Note `Copy` itself works: a `Save`d copy lands in `cache/attach-out/<sha>/16276.jpg` at 56,671 bytes, and the keyboard clipboard strip shows the item.
- Screens: `shots/k07.jpg`, `shots/b09.jpg`, `shots/b10.jpg` (Journal) and `shots/n07.jpg` flow.
- Related: Android's text-copy path works (see item 6 below): copying a Comment with files and pasting into another Task brings the files (417bb90e verified).

### 2. After the phone app is force-stopped and restarted, the phone and Mac never reconnect (HIGH for ADR 0030 usability; may be environmental)
- Repro: pair, sync once (worked), then `am force-stop` the phone Sandbox and relaunch it (23:20). Tap Sync now on both devices over 5+ minutes.
- Expected: reconnects within seconds (earlier sessions did). Actual: the phone logs `sync: connected to a paired device by_me=true` every 5 to 30 s, yet the Mac log shows no new connection and no session after 23:12; phone shows the Mac as "Not nearby ... synced 12 min ago"; Mac still shows the phone green "Up to date, synced 11 min ago" (stale label, no warning).
- Network is fine (ping 12 ms, Mac Sandbox listening on 61803, phone on 47311). Production Mnemora (not touched) listens on 47311 on the Mac, which is the phone's default port: the phone may be dialling the wrong port/app. I did not investigate further and changed no settings.
- Impact: the phone to Mac collapse test (13, below) could not complete, and phone ticks made after 23:20 never reached the Mac.
- Also: the Mac "Up to date" badge is shown for a peer it has not talked to for 11 min. Low severity on its own.

## Results

| # | Check | Result | Notes |
|---|-------|--------|-------|
| 1 | Launch, no FATAL | PASS | a01-launch.jpg, logcat 0 FATAL on all runs |
| 2 | Image paste, Comment and Journal | FAIL | bug 1 ("That file is empty") |
| 3 | Open image and PDF from a Comment | PASS | image opens the chooser (ResolverActivity), PDF opens too (c05, c06, e01, e02) |
| 3 | Same from the widget sheet | PASS | m03w (image chooser), m04w (PDF chooser); Back returns to the sheet |
| 3 | Copy | PASS (menu + copy puts a content URI; keyboard strip showed it) | k03 |
| 3 | Share chooser (cancelled) | PASS | c05-style resolver shown, cancelled with Back |
| 3 | Save to... | NOT RE-RUN | menu shows Copy, Share, Save to..., Remove (k03); the stored-file bridge path is shared with Copy and open, which work |
| 4 | Share 2 images from Files to Mnemora Sandbox, app running | PASS | two chips (qa-final-a.jpg, qa-final.pdf in l11 after removal of the other; both arrived), l10/l11 |
| 4 | Same with app cold (force-stopped) | PARTIAL | cold start of the app was done earlier in the session but the 2-image share while cold was not repeated this run |
| 5 | Widget sheet 26 MB file | PASS | chip "Over 25 MB: not sent" (m08w); limit read from Rust |
| 6 | Copy Comment with files, paste into another Task | PASS | qa-final.pdf re-attached with the text (n09) |
| 7 | Sub-task: cascade tick + Undo | PASS | "Completed 'Parent QA' and 2 sub-tasks" toast, Undo restored all (o01b, o03) |
| 7 | Widget sheet Sub-task row opens | NOT RUN | Sub-task row seen in the widget sheet (m02w, "QA sub one"); tap not repeated |
| 8 | No square ring on Comment composer | PASS | rounded outline only (i01, n03, n09) |
| 9 | Pair Mac Sandbox with phone Sandbox | PASS (already paired) | listed as I2301 / Hemang's MacBook Air; Wi-Fi; no OS settings touched |
| 10 | Phone Journal Entry + photo arrives on Mac, blob matches | PASS | Entry text arrived; photo blob on Mac `b6717590...` shasum equals original (187,819 B). Thumbnail present |
| 10 | Phone Task Comment + PDF on Mac | PASS | comment at 23:02:14, appeared with Sync now at 23:06:45 within 1 s; blob `4a9fb9d3...` shasum identical to the original (193 B) |
| 10 | Cloud badge behaviour | NOT OBSERVED | too quick to catch; no badge seen |
| 11 | Mac PNG on a Comment arrives on phone, opens | PASS | posted 23:09:28, Sync now 23:12:10, blob on phone at 23:12:18 with identical sha256 (202,362 B); chip shows in the Task, tap opens the chooser |
| 12 | Dedupe across devices | PASS | phone attached the same photo: unique non-thumb blobs 17 before and 17 after, file list identical (diff SAME) |
| 13 | Mac sub-tasks nested on phone and widget | PASS | "Parent QA 0/2" nested on phone and the widget Sub-tasks row/count (the "Write a cover letter template" widget shows 0/1) |
| 13 | Collapse on phone syncs to Mac | FAIL / BLOCKED | phone logged `collapsed:true` locally (change_log) but the Mac never received it; blocked by bug 2 |
| 14 | Timings | see below | |

## Timings (rough)
- Records: when both devices are connected, a Comment or Entry reaches the other side in about 1 s after a sync round (Comment created 23:02:14, on Mac DB within 1 s of Sync now at 23:06:45). Without the Mac tapping Sync now, the phone's own auto round took minutes (the Android foreground only runs while the app is the active one; the picker/chooser screens interrupt it).
- Files: blobs landed about 1 s after the records (PDF 193 B, PNG 202 KB, JPG 188 KB each under 2 s), i.e. effectively simultaneous at this size. Thumbnails arrived with the files.

## Cleanup
- Mac Sandbox quit by PID 41882 (verified target/debug path) and the dev wrapper (with-env, node, vite, cargo-tauri) killed; no processes of mine remain. Production Mnemora (61256) was left alone and still runs.
- Gradle stopped after the APK install. Phone Sandbox left installed, widget untouched. Pushed files removed from /sdcard/Download (only `16276.jpg` from the app's own Save remains). Pairing left in place.
- Test data left in the Sandbox: Entries "QAfinal phone entry one", "Dedupe test", Comments "QAfinal phone comment PDF" (two tasks), "Q" with a PNG, and a collapsed "Parent QA" on the phone.
