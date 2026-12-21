# Device QA: Sub-tasks (2026-12-20), rerun on commit 7d96849f

Phone 10BD8H0UM50004X, 1080x2400, density 440. Sandbox app only (`com.hemang.mnemora.sandbox`).
Build: `make android-sandbox`, 1:46 (earlier build 1:43), installed with `adb install -r`, Success. Gradle stopped.
APK: /Users/mandalorian/Documents/Code/Mnemora_v1/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
Launch: the launch crash is fixed. The app opens, and there is no FATAL in logcat for the whole run.
Screenshots: this folder, `tNN.jpg` (app), `hNN.jpg`/`wNN.jpg` (widget). Dark theme throughout.

## Bugs (most severe first)

### 1. MEDIUM-HIGH: widget Task sheet, tapping a Sub-task row does nothing
- Repro: add a "Todo (Sandbox)" widget (Inbox view), tap the parent "QA Trip" to open the widget Task sheet, then tap the row "Flights", "Visa" or the row's empty right side (tried 5 taps, text, blank area, different rows).
- Expected: the Sub-task's sheet opens (`List › Parent ›` header, no Move to...). Actual: nothing happens and nothing is logged. `adb logcat` shows no second `TaskSheetActivity` start (only one "Displayed" line); `dumpsys activity` shows one TaskSheetActivity.
- Other controls on the same sheet work (fold chevron, ticking, "+" quick add, ⋯ menu), so the click reaches the sheet.
- Likely cause, not verified: `TaskSheetActivity.stacked()` launches the same class with `FLAG_ACTIVITY_NEW_TASK` and no `MULTIPLE_TASK`/`CLEAR_TASK`, inside a task whose root is already `TaskSheetActivity` with the same affinity. Android then just brings that task to the front instead of starting a second instance. `openSheet()` in `TaskSheetActivity.kt:325` is the call site.
- Consequence: B14 items "tap row opens the Sub-task sheet", "`List › Parent ›` header with no Move to...", "Back returns" and "the crumb opens the parent" cannot be reached on the widget, so they are blocked.
- Evidence: h17.jpg, h18.jpg, h19.jpg, h25.jpg (the sheet unchanged after taps).

### 2. LOW-MEDIUM: fold hit area on a parent row overlaps the lower half of the title
- Repro (Inbox, parent "QA Trip" folded or not): tap the title text at its lower half (about y=396 px, device px) instead of its upper half (y=368).
- Expected: opens the Task sheet. Actual: toggles the fold. The upper half of the text opens the sheet.
- Cause: the fold button has `before:-inset-y-3.5` (14 px each side), which reaches into the title line above (`TaskRow.svelte`, ~line 376).
- Measured hit size of the fold control (tap probes around the chevron): it works about 42 px (15 dp) above and below its centre, so about 30 dp tall in total, not 44 dp; 50 px below did not work. Horizontal reach not measured.
- Evidence: t39.jpg (folded after tapping the title), t40.jpg (sheet opened after tapping 28 px higher).

### 3. LOW (not reproduced): Undo after deleting a Sub-task tree restored nothing once
- Case: first run, tree "QA Trip" with 3 Sub-tasks, a second-level Sub-task, one comment, one dated and one done Sub-task, and a parent that had been closed and reopened. Delete confirm "Delete “QA Trip” and 4 sub-tasks?" appeared, the delete happened ("Deleted ... and 4 sub-tasks" toast), then tapping Undo at the toast did nothing. The Activity page showed 4 "Deleted" rows and no restore. The Inbox, Today and All views no longer listed it.
- Not reproduced twice: a plain 3-Sub-task tree, and a tree with a second-level and a done Sub-task, both restored correctly with Undo (t58.jpg, t66.jpg).
- Possible factors: the comment, the date, the earlier close/reopen history, or my tap landing after a transient white-frame glitch (see 4). Worth a retry by the coordinator.
- Evidence: t45.jpg, t47.jpg, t48.jpg, t53.jpg.

### 4. LOW: transient white frame while the WebView redraws
- Seen four times: after Delete (t46), after a long drag attempt (t59), and on opening Activity (a3). The bottom of the screen is white for about 1 second and then repaints. Only caught by screencap, so it could be a screenshot artefact of the debug build.

### 5. LOW/Info
- The cascade-reopen toast "Reopened “QA Trip” too" has no Undo button (A4). The other cascade toasts do.
- The native quick add toast says `Added to “Inbox”` for a Sub-task (h22.jpg), not "Sub-task of ...".
- The widget Task sheet "Completed “QA Trip” and 4 sub-tasks" counts a second-level Sub-task (Hotel); consistent with the app, noted for clarity.
- The Sandbox data has duplicated seed Tasks (each seeded Task appears twice). Not related to Sub-tasks.

## Results

| # | Item | Result | Notes / evidence |
|---|------|--------|------------------|
| 0 | Build, install, launch, no FATAL | PASS | 1:46; app launches (t01) |
| A1 | Indent, `⤷ done/total`, fold, done struck through under open parent | PASS | t19, t25, t28; fold hit area about 30 dp tall (bug 2) |
| A1 | Parent inside a List | NOT TESTED | only Inbox parents created |
| A2 | Today shows dated Sub-task flat with "↳ QA Trip" | PASS | t26 |
| A2 | Upcoming | NOT TESTED | no future-dated Sub-task made |
| A3 | Tick parent: "Completed “QA Trip” and 3 sub-tasks"; Undo restores; untick parent alone keeps Sub-tasks ticked | PASS | t27, t28, t33 |
| A4 | Untick Sub-task of closed parent: parent reopens, "Reopened “QA Trip” too" | PASS | t36 (no Undo on that toast) |
| A5 | Won't do cascades ("Won’t do “QA Trip” and 1 sub-task"), Undo | PASS | t42 |
| A6 | Delete names count ("and 4 sub-tasks"), Undo restores tree | PARTIAL | restores on 2 of 3 tries (bug 3) |
| A7 | Task sheet Sub-tasks section; "+" quick add on top, no List chip; type, Date picker opens above, Enter adds and stays open, second add; Back closes only quick add (keyboard first, then quick add) | PASS | t06-t12 |
| A8 | Breadcrumb `Inbox › Parent ›`, tap opens parent | PASS | t13, t67, t68 (shows only the direct parent, not the whole chain) |
| A9 | Long-press drag indents and un-indents; guide line and tooltip "Sub-task of Flights" / "Sub-task of QA Trip" on screen | PASS | t61-t64 (needs `input motionevent`; `input swipe` does not long-press) |
| A10 | History: "Added sub-task ...", "Done with 3 sub-tasks" | PASS | t43 |
| A11 | Focus fix: Comments composer, after send, paperclip menu, ⋯ menu, Journal composer, quick add | PASS | no square ring, only the frame's soft ring: t14, t15, t17, t18, t72, t04 |
| A11 | Attachment chip ring | NOT TESTED | no file attached (needs a picker) |
| B | Sandbox widget | ADDED | the home screen widget was Production's (package `com.hemang.mnemora`), left untouched; a new "Todo (Sandbox)" widget was added through the launcher picker (h9-h11) |
| B12 | Inbox view parents only with `⤷ 1/2`; Today view dated Sub-task flat with "↳ QA Trip" | PASS | h13, w1, w3; All/List views not checked, Upcoming not checked |
| B13 | Tick parent on widget: Sub-tasks close, count/list update | PASS | w4, w5, w9 (Hotel left the Today view) |
| B14 | Sheet Sub-tasks card n/m, fold, ticking rows | PASS | h14-h16, h26 |
| B14 | Tap row opens Sub-task sheet; header; no Move to...; Back; crumb opens parent | BLOCKED by bug 1 | |
| B14 | "+" native quick add "Sub-task of “QA Trip”", no List chip, stays open, 2 adds | PASS | h21-h24 |
| B14 | Cascade toast + Undo | PASS | h26, h27 ("Completed “QA Trip” and 4 sub-tasks") |
| B14 | Won't do cascade + Undo | PASS | h29 |
| B14 | Delete confirm (names 5) and Undo bar over home | PARTIAL | confirm PASS (h30), bar over home shows (h31); my Undo tap came after it had lapsed (about 3-4 s) and hit the launcher's Camera icon (it opened Camera's privacy dialog, which I did not accept; I went Home). Undo over home NOT verified |
| B15 | Widget themes | NOT TESTED | only the app-matching dark theme; its meta line ("↳ QA Trip", `⤷ 1/3`) is readable |
| C | Create, complete, reorder (drag) | PASS | t04-t05, t25, t61-t64 |
| C | No crash | PASS | no FATAL / AndroidRuntime errors in logcat |

## Notes for the next agent
- Sandbox has a test tree "QA Trip" (Flights, Hotel dated today, Packing done) in the Inbox, closed by the last widget tick, and a Sandbox widget on the first launcher page, showing the Today view.
- Side effects of my run: a stray one-letter Journal draft was discarded; the Sync page was opened (nothing paired); Camera app was opened once by a mistimed tap.
- Vite processes (pid 3137, 3144) were already running before I started and are not mine.
