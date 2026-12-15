# Row-swipe removal QA, 2026-12-07 (branch fix/remove-row-swipe, 3247fc7)

Setup: Brave "Agent Browser" profile on the built-in display (screen.width 1366, window x about 3), viewport 390x844 DSF 2, touch emulation, `html[data-phone]` set, real touch via CDP `Input.dispatchTouchEvent` (fast flicks 60ms, normal 150ms, slow drags 1.5s). Sandbox data in memory; I added tasks alpha/bravo/charlie (Today), delta/echo/foxtrot (tomorrow) and a list Work (w-one..w-three). Screenshots are numbered PNGs in this folder.

| # | Item | Result |
|---|------|--------|
| 1a | Today, right swipe on row title: stays Today (start of walk); left: Upcoming. No completion, no When, no Task sheet, no coloured background mid-drag (08) | PASS |
| 1b | Upcoming rows: left goes Inbox, right goes Today. Nothing completed or opened | PASS |
| 1c | Inbox rows: right goes Upcoming, left goes All. All rows still open and unchanged (10 Inbox tasks) | PASS |
| 1d | All rows: right goes Inbox, left goes Done | PASS |
| 1e | List (Work) rows: right goes Done, left stays (end of walk). Nothing completed | PASS |
| 1f | Done, completed row: right goes All, left goes Lists; "alpha today" stays completed (no reopen); mid-drag no background (22) | PASS |
| 2 | Fast flick (60ms) and slow drag (1.5s) on rows give the same view change | PASS |
| 3a | Swipe starting on the checkbox: no view change, nothing completed | PASS (right swipes only; left was a 28px stub because the checkbox sits at the screen edge) |
| 3b | Tap on checkbox completes, "Completed ... Undo" toast (17) | PASS |
| 4 | Tap on row opens Task sheet (Today, Work list) | PASS |
| 5a | Hold 750ms: row lifts (bg-hover, shadow, 23) | PASS |
| 5b | Release after hold shows the menu | FAIL |
| 5c | Hold then move drags the row (ghost chip and drop line show, 25) and release drops it | FAIL |
| 6 | Vertical scroll over rows (All, 1140/787 scroll height): scrolls, no view change, no lift; diagonals (50x300, 60x320, 80x270) and a fast vertical flick scroll, no view change | PASS |
| 7a | View swipe from page title, segment bar, Upcoming day heading, empty space below content | PASS |
| 7b | Week strip: left 7-13 Dec to 14-20 Dec, right back; view stays Upcoming | PASS |
| 7c | Tab-bar flick: Todo to Activity, back, to Journal, back | PASS |
| 7d | Toast swipe left dismisses toast; view unchanged | PASS |
| 8 | Desktop 1280: mouse drag reorders (Water plants moved below Buy oat milk), click opens Task sheet | PASS |

## FAIL 5b and 5c: releasing a lifted row never reaches the drag handler (menu and drop are dead)
Repro (phone layout, touch): Todo, Today (or Inbox). Touch a task row title and hold 750ms (row lifts). Release without moving: no menu appears (no `[role=menu]`, no DOM added at all over 900ms). Or hold, move down about 60px (drop line and "bravo" ghost chip appear), release: the drop never happens, and the ghost chip, drop line and faded row stay on screen until Escape.
Cause (evidence): in `src/modules/todo/TaskRow.svelte` the new `onpointerup` calls `e.stopPropagation()` when the row was lifted. Svelte delegates `pointerup`, so that handler runs at the document, and stopping propagation there keeps the event from reaching the `window` bubble-phase `pointerup` listener that `drag.svelte.ts` (`#hold` adds `window.addEventListener('pointerup', this.#up)`) relies on for the menu tap and the drop. Measured: after a lifted release a bubble listener on `document` and on `window` received no `pointerup`; capture listeners and a control tap on a non-row both received it normally. Pressing Escape clears the stuck state.
Suggested fix: do not stop propagation (the view swipe can be skipped another way, for example TodoPage ignoring a pointerup whose row was lifted, or checking `touch.swallowsClick`/a flag), or listen for the drag in capture phase.

## Notes
- The swipe ends over blank area just under "Group: Day" on Upcoming (y about 219) did nothing; that is the Group button's padding (buttons are excluded from view swipes by design), not a row issue.
- Click swallowing was only checked as "no sheet or dialog opens 700ms after a row swipe" (CDP touch moves do not synthesize a click); one real click was observed after the hold-release (a tap-length gesture) and was not harmful.
- Vite on port 47821 killed (pgrep empty); browser closed.

## Re-QA after hold fix
Setup: same as above (Brave "Agent Browser" profile, built-in display screen.width 1366, 390x844 DSF 2 touch emulation, `html[data-phone]`, real touch via CDP `Input.dispatchTouchEvent`; fresh in-memory sandbox with 15 Today tasks alpha..oscar). Screenshots are the `r2-*.png` files in this folder.

| # | Case | Result |
|---|------|--------|
| 1 | Hold bravo 750ms, release unmoved: menu opens (Open, Quick edit, When..., Priority..., Move to list..., Won't do, Delete) (r2-02); tapping When... opens the When sheet (r2-03b); view stays Today | PASS |
| 2 | Hold, move 60px down, release: ghost chip and drop line show mid-drag (r2-04), bravo drops below charlie, ghost and line gone (r2-05); a 300px scroll right after scrolls the list (scrollTop 0 to 312) (r2-06); view stays Today | PASS |
| 3 | Hold, move 100px sideways, release: no view change, no menu, no sheet, order unchanged (r2-07, r2-08), i.e. behaves as a drag | PASS |
| 4a | Tap with 6, 10 and 14px sideways drift on a row opens the Task sheet | PASS |
| 4b | 100px sideways swipe on a row changes view (Today to Upcoming) and opens no sheet (r2-10) | PASS |
| 5 | Row swipe left and right changes view, nothing completed ("0 of 15 done" kept); checkbox tap completes ("1 of 15 done", r2-11); plain tap opens Task; vertical scroll scrolls with no view change; swipe on page title, segment bar and empty space (Upcoming) changes view; desktop 1280 mouse drag reorders (bravo below charlie, r2-13/14) and click opens the Task | PASS |

Notes
- A drift tap of 20px opens no sheet, but the browser itself fires no `click` at all for a 20px touch move (a capture `click` counter stayed 0 on a plain heading too, 1 at 10px), so this is the engine's touch slop, not the app. Drifts up to 14px do open the Task.
- My first When... tap missed only because my script re-applied device emulation (a resize) which closed the menu; the same tap in a single run works.
- Swiping right on the page title on Upcoming did not change view (probably the week strip or Group controls at that y); right swipes from the segment bar and empty space did.
- Vite on port 47821 killed; nothing written outside this folder (helper script lives in the session scratchpad).
