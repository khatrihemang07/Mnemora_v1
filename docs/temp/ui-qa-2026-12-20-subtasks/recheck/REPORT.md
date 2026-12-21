# Sub-tasks recheck, 2026-12-20 (commit d332ba12)

Setup: pnpm dev (mock backend) in ego-browser on the built-in "Color LCD" (window at screenX 1920, screen 1280 wide, viewport 1268 px). Phone = 390x700 device-metrics override plus touch emulation (CDP touch events). Dark Reader could NOT be turned off (its toggle lives in the extension UI; removing its style tags made it re-inject at once), so colour and contrast judgements are made through Dark Reader.
Screenshots are in this folder: `rNN` is desktop, `mNN` and `nNN` are phone.

## Results

| # | Item | Result | Screenshots / notes |
|---|------|--------|---------------------|
| 1 | Phone quick add from the Task sheet (parent and leaf) | PARTIAL / FAIL (Date picker) | Usable now: it takes focus, typing works, Enter adds and the card stays open, a 2nd add works (parent: Sub-tasks 1/4 to 1/6; leaf: 0/2), the Priority popover works, and Esc closes only the quick add and leaves the sheet open. FAIL: the Date button opens the Date picker underneath the quick add (see bug A), so a date cannot be set. m04, n08, n09, n10, n11, n12 (leaf), n02, n03, n04 |
| 2 | Desktop inline quick add below the rows, covers none | PASS | r04, r05 (6 rows all visible above the card). On a leaf, the "Sub-tasks 0/1" header and the new row stay visible above the card (r10) |
| 3 | No List chip in parent mode | PASS | r04, r05: chips are Date, Priority, Notes only (desktop). The phone card has Date, Priority only (m04) |
| 4 | Desktop: Esc closes the quick add, next Esc closes the sheet | PASS | Parent: after 2 adds, Esc 1 closes the quick add (sheet still open), Esc 2 closes the sheet (r06, r07). Leaf: same (r10) |
| 5 | Phone drag tooltip inside viewport, long titles truncate | PASS | n14 (tooltip right edge 354 of 390, ellipsis on "Sub-task of ..."), n15 (a 100-character title is cut with "..."; tooltip right edge about 366) |
| 6 | Desktop keyboard-focused row shows its checkbox | PASS, with a caveat (Dark Reader on) | r19, r20: the focused Goa parent row now shows its diamond, edge rgb(77,84,87) through Dark Reader on a grey-tinted row. It is visible but still low in contrast. A focused leaf row with Priority or done tone (Book flights) reads clearly (r18). Not judged against the real tokens |
| 7 | Toasts | PASS | 1 open Sub-task: `Completed “Compare prices” and 1 sub-task`. Several: `Completed “Book hotel” and 3 sub-tasks`, `Completed “Plan the Goa trip” and 7 sub-tasks` (r14, r15, r25). Won't do: `Won’t do “Compare prices” and 1 sub-task`, `Won’t do “Plan the Goa trip” and 7 sub-tasks` (r17, r26). Reopen: unticking Pay the deposit under closed Book hotel gives `Reopened “Book hotel” too` (r21). Unticking Check cancellation terms under closed Compare prices and closed Book hotel gives `Reopened “Compare prices” and 1 above it` (r22). Undo restored the tree each time |
| 8 | Phone chevron/count tap target | PASS | Visible button 53.9 x 20 px, but its `::before` extends the hit area by 4 px each side and 14 px above and below, so about 62 x 48 px. Taps 13 px above and 22 px below the label both toggled (n16) |
| 9 | Parent/child History lines | PASS with a mock gap (bug B) | `Added sub-task to Water plants` is on the new child's History (r31). The parent Goa shows `Done with 7 sub-tasks` (r28-Plan-the-Goa-trip). `Moved under Water plants` and `Moved out of Water plants` appear for a Task created in the session (r33). Seeded Tasks show no "Moved under" line, see bug B |

## Regression pass

| Flow | Result |
|------|--------|
| Tick parent then Undo | PASS (Goa and Book hotel restored; the Sub-tasks done before stay done) |
| Delete parent, then Undo | PASS (confirm says "Delete “Plan the Goa trip” and 9 sub-tasks?", whole tree restored; r40, r41, r42) |
| Drag nest / un-nest | PASS on desktop (Plan weekend hike nests under Call HDFC, r23/r24; Fertiliser out and back in, r32). Phone long-press drag lifts and shows the guide (n13, n14) |
| Breadcrumb | PASS (`Inbox > Call HDFC about card >` over the nested Task, r29-hike-history) |
| Phone tick parent | not re-run (not changed) |

## Bugs

### A. High, phone: the Date picker is hidden under the quick add
- Repro: phone width, Inbox, open a parent or leaf Task sheet, tap "+" (or "+ Add sub-task"), type a title, tap "Date". The same happens in the plain "+" FAB quick add (Today chip).
- Actual: the picker opens (`role=dialog` "Date ... Tomorrow ..." is in the DOM) but renders behind the quick add's scrim, so nothing shows.
  - `elementFromPoint` at the picker's "Tomorrow" row returns the quick add's `bg-scrim`.
  - The picker's Sheet is `z-50`; the quick add is now `z-55` (card in QuickAddCard.svelte, layer in ModalLayer.svelte).
  - Tapping where the picker should be shows "Add this task? Keep editing / Discard / Add".
  - On main the card was `z-50` and the picker, later in the DOM, sat on top, so this is a regression from 1833700e and d332ba12 (z-55).
- Screens: n02, n03, n04, n07. The Priority popover is unaffected (n09).
- Fix idea: raise the Date picker Sheet above z-55 when opened from the card, or lower the card back to z-50 for the plain FAB.

### B. Low, mock only, History: no "Moved under" line for seed Tasks
- Repro: nest the seed Task "Plan weekend hike" or "Buy oat milk" under another row by drag, then open its sheet and "Show all".
- Actual: the History shows only the seed lines (r29-hike-history). Tasks created in the session do show "Moved under ..." and "Moved out of ...". Probably the seeded record merges into one record in the mock (`mock-todo-activity.ts` or session handling), and is unlikely to be a Rust problem. Check on the real app.

### Notes
- "Added sub-task to X" is on the child's History, not the parent's. The parent's own History has no line for an added child (by design or a gap?).
- In the plain phone quick add, the typed title was empty after the next `ego-browser` round. That is likely a tool artifact (page blur between rounds), but it matched bug A's flow, so recheck after fixing A.

## Cleanup
The dev server was killed (`pgrep -fl vite` empty) and the task space "subtasks recheck" closed; the device-metrics override was cleared. The other session's ego-browser spaces were left alone. No app code was edited.
