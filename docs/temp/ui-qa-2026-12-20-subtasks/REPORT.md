# Sub-tasks UI QA, 2026-12-20 (branch feat/subtasks-attachments)

Setup: `pnpm dev` (web mock, port 47821) in ego-browser on the built-in display (window at x=1920, maximized, 1268 px wide). Phone layout was a 390x700 device-metrics override with touch emulation (the window cannot go narrower than 900 px). Dark Reader is present; Light theme was not judged. All screenshots are in this folder. `dNN` is desktop, `pNN` is phone. The mock state resets on page reload.

## Bugs

| # | Sev | Where | Summary |
|---|-----|-------|---------|
| 1 | High | Phone | Quick add opened from a Task sheet ("+" / "+ Add sub-task") is inert. |
| 2 | Medium | Desktop | The inline quick add covers the Sub-tasks list in the Task sheet. |
| 3 | Low | Desktop | Escape needs three presses to leave the sheet after adding a Sub-task. |
| 4 | Low | Phone | The drag tooltip is clipped at the right edge. |
| 5 | Low | Desktop | The keyboard-focused parent row shows no checkbox. |
| 6 | Low | Both | Toast wording for cascades is inconsistent. |

### 1. High, phone: quick add from a Task sheet is inert
- Steps: phone width, Inbox, open "Plan the Goa trip", tap the "+" in the Sub-tasks header (or "+ Add sub-task" on a leaf Task).
- Expected: quick add opens preset "Sub-task of ...", the title field takes focus, and the Date, Priority and Add buttons work (step 8).
- Actual: the quick add shows, but it sits under the Task sheet's modal lock.
  - `document.body.style.pointerEvents` is `none`, and the quick add's wrapper, scrim and card compute to `pointer-events: none`.
  - Focus stays on the "+" button, so typing goes nowhere (typed text and Enter had no effect).
  - The Date button reports "dialog intercepts pointer events", and tapping the title field does nothing.
  - The card is dimmed (screenshots p08, p08b, p10-state).
- Escape closes the Task sheet under it, not the quick add.
  - Only then does the quick add become live: the field gets focus and Enter adds, and the quick add stays open (p09).
  - So Sub-tasks can be added on the phone only after closing the sheet, and then not from the sheet's own context.
- Cause: the quick add is a separate portal at z-55 outside the sheet's focus and pointer lock, so the modal lock disables it.
- Desktop is not affected: its quick add is inline inside the sheet.
- Screenshots: p07, p08, p08b, p10, p10-state, p11.

### 2. Medium, desktop: the quick add covers the Sub-tasks list
- Steps: open a parent's sheet, click "+" in the Sub-tasks header.
- Expected: the quick add does not hide the Sub-tasks.
- Actual: the card (title, then Inbox/Date/Priority/Notes chips) renders inline over the list.
  - It hides "Book hotel" and "Call the travel agent", and clips the "Book flights" row (d24, d25, d26).
  - Rows stay hidden until it closes. On a leaf Task it hides the "Sub-tasks" header, so a new Sub-task is not visible until you close it (d43, d44).
- It stays open for further adds (works), but you can't see what you added.
- Fix idea: push the list down (flow layout), or render the new rows above the card.

### 3. Low, desktop: Escape needs three presses
- Steps: open a sheet, "+" to quick add, type a title, Enter, then press Escape repeatedly.
- Expected: Escape 1 closes the quick add, Escape 2 closes the sheet.
- Actual: Escape 1 closes the quick add and focus returns to "+", which shows its "Add sub-task" tooltip. Escape 2 does nothing visible (the tooltip seems to absorb it). Escape 3 closes the sheet. It happened in 3 of 3 runs (d29, d30).

### 4. Low, phone: drag tooltip is clipped
- Steps: long-press "Buy oat milk" and drag right.
- Actual: the tooltip "-> Sub-task of Plan weekend hike" runs off the right edge of the screen and reads "Sub-task of Plan weekend" (p15).
- Expected: the tooltip stays within the viewport.

### 5. Low, desktop: no checkbox on a keyboard-focused parent row
- Steps: Inbox, press ArrowDown 6 times.
- Actual: the focused "Plan the Goa trip" row shows no checkbox, while mouse hover on other rows shows it tinted (d15). Not retested on a leaf row.

### 6. Low, both: cascade toast wording
- Parent plus 8 open Sub-tasks: `Completed "Plan the Goa trip" and 8 sub-tasks`.
- Parent plus 1 open Sub-task (Pack): the toast read `2 Tasks completed`, with no names.
- Unticking a Sub-task of a closed parent: `Reopened "Pack" and 1 more too`.
  - "and 1 more too" is clumsy, and it never says which Sub-task you unticked.
- Plain Task toasts name the Task (`Completed "Call the travel agent"`).

## Step results

| Step | Desktop | Phone | Screenshots / notes |
|---|---|---|---|
| 1 Inbox tree | Pass | Pass | d02-d05, p03, p04. Indent is 20 px per level, 4 levels deep. `⤷` counts are direct children only: Goa 1/4, Book hotel 0/2, Compare prices 0/1, Pack 0/2. The chevron collapses and expands. Pack starts collapsed. Done Sub-tasks are struck through under an open parent. |
| 2 Today and Upcoming flat rows | Pass | Pass | d01 (Today and Done today), p01, p02. Flat rows with "↳ Plan the Goa trip" and "↳ Book hotel". Done rows in the Done view carry the parent line too (d09). |
| 3 Tick parent, Undo, untick parent | Pass | Pass (tick and Undo) | d06, d07, d09-d11, p05, p06. The toast names "8 sub-tasks", and Undo restores exactly those (Book flights stays done). Unticking the parent alone leaves all Sub-tasks done (the parent shows 4/4 open). |
| 4 Untick Sub-task of a closed parent | Pass | Not run | d13, d14. The parent and its ancestor reopen, with the toast "Reopened ... too" and counts correct (Pack 1/2, Goa 3/4). |
| 5 Tick last open Sub-task | Pass | Not run | d12. The parent stays open and the toast is the plain one. |
| 6 Won't do on a parent | Pass | Not run | d15, d16, d17. ⇧Space gives "Won't do "Plan the Goa trip" and 8 sub-tasks", and Undo restores it. |
| 7 Delete a parent | Pass | Pass | d18-d22, p21-p23. The confirm names the count ("and 9 sub-tasks?", 10 on the phone after an add). The deleted toast has Undo, and Undo restores the whole tree with the collapsed state of Pack kept. The row menu has no "Add sub-task" or indent items. |
| 8 Task sheet, quick add | Pass with a bug | FAIL | d23-d31, p07-p10. Desktop: the "Sub-tasks 1/4" section with chevron and "+" works. Quick add is preset, stays open for the 2nd and 3rd add, a date can be set, and the new rows appear in the section and the Inbox (d30). Bug 2 applies. Escape is flaky (bug 3). Phone: the section is OK, but bug 1 applies. |
| 9 Sub-task sheet breadcrumb | Pass | Pass | d31, d32, p12, p13. `Inbox > Book hotel >` shows the immediate parent only (for a level-3 Task it does not show the grandparent). Tapping the parent opens its sheet. |
| 10 Drag to indent | Pass | Pass | d33-d38, p14-p19. Desktop: nest under the row above (guide and label "-> Sub-task of Plan weekend hike"), un-nest ("-> Top level"), and the subtree moves with its parent (Pack stays collapsed). Phone long-press (touch) nests, un-nests and moves a subtree. Bug 4 applies. |
| 11 Keyboard | Pass | n/a | d39, d40. ArrowDown skips the collapsed Pack's children. ⌥↑/⌥↓ reorder among siblings and carry the subtree. ⌥↓ on the last sibling does nothing. |
| 12 Activity page | Blocked (mock) | Blocked | d41, d46. The mock's Activity page is a static seed with no Sub-task rows (no "Sub-task added/moved" rows, no cascade rows), and live actions create none. The parent's History in the sheet shows only Created, Reopened and Restored, with no "Sub-task added" line. Needs a check on the real app. |
| 13 General UX | Pass with notes | Pass with notes | See observations. Zero console errors or exceptions in the flows run (cascade, Undo, quick add, sheets, Activity). |

## UX observations
- Long Sub-task titles wrap (up to 2 lines at depth 4) and stay aligned (d45), without truncation or overlap.
- Touch targets on the phone:
  - the checkbox is 30x30;
  - the chevron plus count button is 54x20, which is small as a tap target;
  - the title row is about 51 px tall.
- Toast Undo button: dark navy on a dark card. This may be Dark Reader, but check it with Dark Reader off.
- The Task sheet on the phone opens at about 64% height, and the Sub-tasks list is mostly below the fold. The height changes when the parent has a priority set.
- The parent breadcrumb shows only the immediate parent, so a deep Task cannot be located in the tree from its sheet.
- The Task sheet for a parent lists direct children only, with no counts or chevrons for nested ones. It is consistent but loses depth.
- Phone date picker flow in the quick add was not verified, because the first date tap closed the quick add's text (unclear after bug 1).
- Spacing and row heights match other rows. The count row ("⤷ 0/2") adds about 20 px of height to parent rows.

## Cleanup
The dev server was killed and the browser task closed. The ego-browser space "console speed walk (seeded)" in the same ego-browser instance belongs to another session and was left alone.
