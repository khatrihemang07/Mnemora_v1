# AI writes: Android final recheck (2026-12-17, round 3)

Branch `feat/ai-writes` at 9f091d2f (commits `da02e584`, `796fc2de`, `9f091d2f`). Debug APK built 23:09, after the last commit (23:08), installed with `adb install -r`. Phone 10BD8H0UM50004X, Sandbox `com.hemang.mnemora.sandbox` only, real touch via `adb input`; CDP over `adb forward` only to find element positions and read the DOM, and read-only DB copies to confirm what was written. Model claude-haiku via the Local AI Wrapper. Backup first: `phone-backup3/`. Screenshots `android3-NN-*.png` beside this file.

AI questions used: 10 (3 appends, 3 add-task, QA-fail, QA-failb, one Try again, one final append). That budget ran out before items 2 (post-change failure) and 5 (Notes / Title wording) could be exercised.

Upgrade: row counts before and after the install were identical (Tasks 43, Entries 53, Conversations 13, AI entries 141, Reflections 29, change_log 497, dismissals 7, Lists 6, module versions core 8, journal 2, todo 5, ai 11, sync 17). App opened on Home (01). Final counts differ only by my QA items.

## Results

| # | Item | Result | Evidence |
|---|------|--------|----------|
| 1a | "Append this line to my QA-… Entry: QA appended", 3 times in fresh Conversations | PASS (2 of 3 appended; the 3rd correctly did nothing) | Run 1 (04): Tool `journal_update` ran, Entry body kept the 3 original lines + blank + "QA appended"; Changes card "Added to Entry ..." with Undo. Run 2 (11): same result via DB (`journal_search` then `journal_update`, body identical). Run 3 (12): the Entry already ended with "QA appended", the answer said so and made no change; no error claimed. A 4th append "QA appended again" (23) worked. No "No such tool" text in any new answer (grep of `ai_entries` shows only the 3 old rows from round 2) |
| 1b | "add a task QA-final due tomorrow", 3 times | PASS (run 1 not in a fresh Conversation) | Three Tasks "QA-final", due 2026-12-18, each with a `todo_create` Tool result and a Changes card "Created Task “QA-final” · Due Fri 18 Dec" (13, 18). The first run was typed into the previous Conversation (my "new Conversation" step failed because the keyboard was up), runs 2 and 3 were fresh Conversations |
| 1c | Entry line-merge Undo: hand edit AFTER the AI append, then undo the AI append | PASS | Hand edit "line two" to "line two HAND" after the append. Undo of the AI append from the Changes card (10): body became `line one / line two HAND / line three` + trailing newline; HAND survived, only "QA appended" went; card shows "Undone  Redo". Repeated from Activity (24-28) on append 4 with a hand edit "line one H2": long-press the "Edited +3 words by AI" row, "Undo Edited +3 words" (26); body = H2, HAND, three, "QA appended"; only "QA appended again" removed; toast "Undid ... Redo" (27); the AI row now shows "· Undone" (28) |
| 2a | Try again on a Run with no changes retries directly | PASS | "Connection failed" (adb link drop, before any Tool ran; no Task existed). "Try again" (21): no confirm, Run started at once ("Question 2 of 2", "Reading your journal and tasks…") and finished with a Changes card for QA-failb |
| 2b | Try again after a change asks "This Run already made N changes. Try again anyway?" and Cancel keeps it | NOT TESTED | I could not make a Run fail after its Tool ran. My watcher (CDP DOM poll for "2 steps done", then `adb reverse --remove`) did not fire in time; the Run completed. Not testable further within 10 AI questions |
| 3 | Conversations Sheet: New Conversation above the nav bar and tappable | PASS | Button CSS bottom 819.7 vs innerHeight 872, fully above the 3-button Android nav bar (14). Real tap on it created a New Conversation and did not go to the launcher (15). With the search field focused and the keyboard up the button sits just above the keyboard (16); real tap closed the Sheet and left a New Conversation (17) |
| 4a | Activity long-press menu fits with a long row label | PASS | "Undo Written Entry on Thu 17 Dec Page · 9 wo…" is ellipsised and the menu spans 20 to 1060 of 1080 px (08); the AI row menu "Undo Edited +3 words" also fits (26) |
| 4b | Undone rows show "Undone" | PASS | AI Entry edit row "Journal · by AI · Undone" (28); QA-failb Created row "Todo · deleted · by AI · Undone" (shown after Undo from Activity) |
| 4c | Day header count no longer says only "50 changes" | PASS | Header reads "50+ changes" with 590 change_log records (07, 24, 28) |
| 5a | Changes card date detail "Due Wed 23 Dec" style and wraps | PASS | "Created Task “QA-final” · Due Fri 18 Dec" wraps to two lines and is not cut off (13, 18) |
| 5b | Detail reads "Notes" or "Title" for a notes/title edit | NOT TESTED | No AI notes/title edit possible in the question budget. An old Conversation from round 2 still renders "Changed Task “QA-recheck” · text": the card text is stored when the Run is made, not re-rendered, so old Conversations keep the old wording |
| 6 | Regression | PASS | App opens (01); Todo Today renders (after relaunch); Journal write, edit, delete via menu; Home Next apply "Made a Task . Open . Undo" + toast Undo (30), inline Undo removed the Task and the item shows its Proposal button again (31); Reflections page Day 16 Dec (32); system Back returns to Home. No `FATAL EXCEPTION` or panic. One logged ERROR, see bug 3 |

## Bugs, ranked

1. **MEDIUM: an AI change to a fresh Entry never shows in Activity and so cannot be undone from there.** `crates/journal/src/activity.rs` `is_edit` treats a text change within 10 minutes of `written_at` as a "typo fix" and drops the row, for every source, AI included. Repro: write an Entry, ask the AI to append a line within 10 minutes. Activity (07) shows only "Written"; the DB has the `ai:run/...` update record (seq 512) with no row. Undo works only from the Changes card. ADR 0028 says every change can be undone from Activity. Fix: always keep rows whose `source` is `ai:` (or undo records), apply the grace only to hand edits.
2. **LOW: "Waiting for Local AI Wrapper · Try now" banner is on the Reflection page while the Wrapper is up** (32), probably from the dropped link; not checked further.
3. **LOW: `ERROR ui: unhandled UI error Transition was skipped. New ViewTransition started` in logcat (23:24:41)**, during quick navigation Journal -> Activity -> Home. Harmless in effect but logged as unhandled. Likely `src/lib/ui` view-transition helper (catch the `finished` promise rejection).
4. **LOW (observed, not conclusive): native text selection handles appeared on the "Today" badge in Activity after a stray long-press on the header** (shown in 24 onwards); selectable header text.
5. **Not a bug, test-tool note:** my first attempt to open an old Conversation tapped an item scrolled under the nav bar and went to the launcher; the list item was clipped by the footer, not the button.

Not reproduced this round: false "No such tool available" claim (item 1a), "Try again" duplicating nothing (2a), New Conversation under the nav bar (3).

## Not tested

Try again after a change (confirm dialog and Cancel); Changes card "Notes" / "Title" wording; Run roll back at the 20-change cap; Sync of the new records; Home/Reflections in dark theme.

## Left on the phone

- APK: feat/ai-writes debug build (Sandbox only) installed and the app running (Reflections/Home), theme Light, AI setting unchanged.
- QA Tasks (all soft-deleted): QA-final x3, QA-fail, QA-failb, "Block out a few hours for the community pool..." (Proposal applied, then undone). QA Entry "QA-final line one H2 ..." soft-deleted. Live Tasks 29, live Entries 39 (same as before).
- 8 new AI Conversations (3 "Append this line...", 3 "Add a task QA-final...", "Add a task QA-fail...", "Add a task QA-failb...") plus one empty "New Conversation" from the last real tap; delete in the AI page if wanted. Tasks table 49 rows (6 new, deleted), change_log +92.
- Home Next: handled mark cleared by Undo, `ai_next_dismissals` gains tombstone rows.
- adb reverse and forward removed; no processes of mine left on the Mac. Backup: `phone-backup3/` in the session scratchpad.
