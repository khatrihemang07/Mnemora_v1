# Device QA recheck, 2026-12-21 (branch feat/subtasks-attachments, HEAD 19f068ff)

Phone 10BD8H0UM50004X (Sandbox only), Mac Sandbox on the built-in display (PID 84289, window "Mnemora Sandbox"). Screenshots in `shots/`.

## Bugs / findings (most important first)

1. **Reconnect after phone force-stop: only works after a manual Sync now on the Mac (MEDIUM-HIGH, matches the known tie.rs behaviour).**
   After `am force-stop` + relaunch (08:25:10 / relaunch 08:25:18) the phone logged `sync: connected to a paired device by_me=true` at 08:25:13, :18, :34, 08:26:34, 08:31:34 (every few seconds then once a minute). The Mac log showed NO new connection for 7 minutes (last line before: 02:55:02Z = 08:25:02 IST-local, i.e. before the stop). Comment "Reconnect B" (created 08:25:30) arrived on the Mac only at 08:32:20, 2 s after I clicked **Sync now on the Mac** (Mac log 03:02:19Z "connected ... received=1"). It never recovered by itself in ~7 min. Same pattern in the earlier cycle, where Comment A (08:22:03) needed Mac Sync now (arrived 08:25:04, log 02:55:02Z) after 3 min of waiting. Mac UI stayed "Up to date, synced 3 min ago" meanwhile (stale label, no warning).
   Nothing changed in code; the Mac only accepts the phone once the Mac itself dials.
2. **Possible: Undo button overlaps the FAB on Todo (LOW, unconfirmed).** On Todo Today the "Completed ..." snackbar's Undo sits at the same height as the "+" FAB (Undo centre real px (914,1778); FAB top edge about y=1776, x 882-1036). Tapping the Undo centre three times opened the "Task name" New-task sheet instead of undoing. I did not get a clean Undo run (later taps hit wrong rows because the list shifted), so treat as "needs a human check". Task Undo was therefore NOT verified.
3. Build gotcha: first two `make android-sandbox` runs failed with `unresolved import mnemora_core::blobs` (stale core fingerprint for the android target). `touch crates/core/src/lib.rs` fixed it; third build succeeded and installed. (No source edited, only an mtime.)

## Results

| # | Check | Result | Timing / evidence |
|---|---|---|---|
| 1 | App launches, no FATAL | PASS | `logcat | grep -c FATAL` = 0, Journal shown (01, 02) |
| 2a | Long-press image attachment, Copy, paste in Journal composer | PASS | chip "188 KB" (real size), saved, Entry "Recheck paste journal" in DB with qa-final-a.jpg 187819 B (06, 07) |
| 2b | Same in Task Comment composer | PASS | chip appeared, Comment "Paste comment 1" saved with image, att row size 187819 (11, 12, 26..) |
| 2c | Copy from Google Photos (⋮ → Copy), paste in Journal | **INCONCLUSIVE / likely FAIL** | Photos said "Copied"; Paste then showed Android toast "Mnemora Sandbox pasted from your clipboard" but NO chip appeared, no "That file is empty" toast, no logcat error (24, 24b, 25b). Tried twice. Photos Copy may put a content:// URI that `copyIn` cannot read or the list was empty; needs a code look. |
| 3a | Comment on phone reaches Mac, both running | PASS only with Mac Sync now | Comment A 08:22:03; arrived 08:25:04 (2 s after Mac Sync now; not on its own in 3 min) |
| 3b | After force-stop+relaunch, next Comment reaches Mac within ~1 min without Sync now | **FAIL** | Comment B 08:25:30; not on Mac at 08:32:18 (7 min); arrived 08:32:20 after Mac Sync now. Mac log: no connection lines between 02:55:02Z and 03:02:19Z. See finding 1 |
| 3c | Force-stop during ~10 MB transfer, relaunch, transfer completes, sha256 equal | PASS (after manual Sync now) | big_recheck.jpg 10,027,728 B, sha 2a5beea1...cc00. Stopped 08:33:31, 1.4 s after Mac sync started; Mac had partial `incoming/...file` of exactly 1,048,576 B (1 chunk). Relaunch 08:33:50; no resume for 80 s (partial stayed 1 MiB, phone logging connects only). After Mac Sync now at 08:35:08 the full file landed in `attachments/2a/` in under 15 s; `shasum -a 256` = original; partial removed. The 19f068ff fix is not observable here because the Mac never saw the restarted phone until it dialled |
| 4a | Sub-task cascade tick | PASS | tick Parent QA: "Completed "Parent QA" and 2 sub-tasks", 3 of 11 done (38); tick cover-letter: "and 1 sub-task" (41), both sub-tasks shown struck in Completed today (47) |
| 4b | Undo | NOT VERIFIED | see finding 2 |
| 4c | Widget sheet opens a Sub-task row | NOT RUN | ran out of the time budget on the Undo/Photos probing; no home-screen widget interaction done |

## Mac log lines around reconnects (`mnemora.2026-12-21.log`, UTC; local = +5:30)
```
02:43:19 sync: started / listening port=61615
02:48:33 connected to a paired device by_me=true / session finished received=15 sent=0   (first Sync now, 08:18)
02:55:02 connected ... by_me=true / session finished received=3 sent=0                  (Sync now after Comment A)
   -- phone force-stop 08:25:10 (02:55:10Z) and relaunch; no Mac lines for 7 minutes --
03:02:19 connected ... by_me=true / session finished received=1 sent=0                  (Sync now after Comment B)
03:03:30 connected ... received=2 sent=0                                               (big file Comment record)
03:05:08 connected ... received=0 sent=0                                               (Sync now: big file blob lands)
```
Phone (logcat) after relaunch: `connected to a paired device by_me=true` at 03:00-ish intervals 5 s, 15 s, 60 s, then each 5 min.

## Cleanup
- /sdcard/Download/big_recheck.jpg and /sdcard/Pictures/gallery_recheck.jpg removed (pre-existing 16276.jpg left).
- Mac Sandbox quit by PID 84289, plus make/dev.mjs/vite (84135, 84137, 84139, 84173); `pgrep` shows no mnemora-app, vite, dev.mjs, gradle or cargo left. Gradle daemon was stopped before the Mac run.
- Sandbox APK (built from this branch) left installed on the phone, still paired. Production app never touched.
- Test data left in the Sandbox DB: Entry "Recheck paste journal", Comments "Paste comment 1", "Reconnect A/B", "Big file" (10 MB), and several tasks ticked complete (Parent QA, cover letter, Northlight, Order new glasses, Return the Amazon parcel) which were not all restored.
