# Browser re-test: feat/ui-uniformity (web mock), 2026-12-04

Setup: `pnpm dev --port 5199`, agent-browser on Brave "Agent Browser" profile (config defaults), window on built-in display (x=1920, 1280x800). AI + Sync enabled in Settings > Modules. Window resized to 800 / 1280 via osascript (min window width is 500, so 390 was done with `set viewport 390 760`).

| # | Check | Result | Evidence |
|---|---|---|---|
| 1 | Activity day headings pinned in a long day | PASS | Pinned heading (sticky clone at top 108) switches Friday -> Thursday while scrolling; 11-activity-scroll-300/800/1300.png |
| 2 | Sync log heading count + pinned | PASS | "Friday, 4 December  Today  33 events" / "Thursday, 3 December Yesterday 41 events"; pinned at scrollTop 1000 and 3000; 20-, 21-synclog-*.png |
| 3 | 800px: buttons collapse, titles intact; 1280 full labels | PASS | 800: buttons 53x28 (icon + key), single line; "Activity" 66/66, "Inbox" 49/49, "All" no truncation (50-activity-800, 51-inbox-800). 1280: "New entry N" 120x28, "New task Q" 114x28 (52-inbox-1280) |
| 4 | Row x alignment with Journal (scrollbar 11px on all) | PASS (note) | Heading x = 419.1 on Journal, Activity, Sync log. Journal time 419.1 / text 497.1; Activity time 419.1, secondary line 497.1, title 517.1 (20px icon before title, by design); Activity chips "All" 419.06, search input 419.06; Sync log row box starts 419.1 (-mx-2.5 row, icon at 419). Sync log rows have icon-left and time-right, so no time column to compare |
| 5 | Todo All grouped by List | PASS | Uppercase hairline label with list icon + count ("INBOX 5"), 40-todo-all-list.png. Only Inbox has tasks in the mock, so a List with an emoji was not shown with Tasks (Errands emoji not seen in All) |
| 6 | 390px day heading | PASS | Date on one line; "14 changes" drops below on Thursday; "5 changes" fits beside Friday (60-activity-390.png) |
| 7a | Fonts serif on content | PASS | h1 and content Fraunces; metadata Inter |
| 7b | N sheet: check and Esc toast | PASS | Both: "Entry added to Today  Open" (70, 71) |
| 7c | 5 Tasks completed grouped toast | PASS | Single "5 Tasks completed  Undo" (72) |
| 7d | Activity search Cmd+F, / ; Go to date Cmd+G | PASS | Both open "Search Activity", Esc closes; Cmd+G opens calendar grid (73) |
| 7e | Top-bar buttons per page | PASS | Home/Todo/Activity: New entry + New task; Journal: New task; AI/Sync/Settings: none |
| 7f | Journal unchanged | PASS | 30-journal.png, 80-journal-1280.png |
| 7g | Console | PASS | Only the known mock warnings (ViewTransition timeout, ResizeObserver, svelte derived_inert) + vite debug; no app errors |

## Bugs
None new. Observations: Activity title text (517) sits 20px right of Journal's entry text (497) because of the leading icon; Sync log tabs row is inset ~6px from the column (tab labels at ~425 vs column 419; cosmetic).

Cleanup: dev server killed, tab closed. adb not touched.
