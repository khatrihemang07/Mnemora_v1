# UI QA: feat/ui-uniformity (web mock), 2026-12-04

Setup: `pnpm dev --port 5199` (Vite + mock backend), agent-browser on Brave "Agent Browser" profile, window moved onto the built-in display (Color LCD, x=1920..3200). The built-in display is only 1280 pt wide, so "wide" = 1280x719 (the Settings page-width Wide setting was still exercised). Also tested 800 and 390 px. AI and Sync Modules had to be enabled and Saved in Settings > Modules (off by default). Mock state resets on reload, and reloading /ai or /sync redirects Home until the Module is enabled again (expected).

## Results

| # | Check | Result | Screenshots / notes |
|---|---|---|---|
| 1 | Fonts serif everywhere, sans only for metadata | PASS | Probed computed font of every text node on Home, Journal, Todo (Today/Upcoming/Inbox/All/Done), Activity, AI, Sync (Devices/Log/Conflicts), Settings: content Fraunces; times, counts, chips, tabs, buttons Inter. 01, 03, 04, 10-*, 20-*. Brand wordmark "Mnemora" stays serif in Sans mode (probably intended). |
| 1b | Font setting Sans/Serif; Journal settings lost Writing font/Text width | PASS | 61, 62, 63, 64, 60. Sans: no Fraunces left on any page incl. sidebar; Serif restores. Settings > Journal has only Page summaries and Spellcheck. |
| 2 | Page width Narrow/Default/Wide equal on every page | PASS | Narrow 568px, Default 680px, Wide 848px on Home, Journal, Todo, AI, Activity, Sync, Settings (Settings 791 at Wide, limited by window). 70-width-Narrow-activity, 70-width-Wide-activity. |
| 3 | Scrollbar at window right edge | PASS | Activity and Sync Log scroller right edge = 1280 = window edge (11px scrollbar), same as Journal. |
| 4 | No jump between pages (column and top gap) | PASS (minor) | Column left identical (425). First-content top 56-68px on Home/Todo/Activity/Settings/Sync; Journal 50 (first heading). Within ~12px. |
| 5 | Journal-style rows, dividers, hover, keyboard ring, drag | PASS | 20-todo-Inbox, 21, 31 (ring + hover bg). Arrow keys select, Alt+Arrow reorders, mouse drag reorders. |
| 6 | Day headings (badge, count, pinned) | FAIL (pinning) | Journal-style large headings with Today/Yesterday badge and count on Activity (54), Todo Today, Todo Done (20-todo-Done). Smart group "NO DATE 5" is a month-divider style label (21). Sync log heading has no count; Activity and Sync log headings do NOT stay pinned while scrolling (54, 55, 56); Journal's does (10-Journal). See bugs 1, 2. |
| 7 | Activity specifics | PASS (see bugs 3, 4) | Time column left, small coloured icons, no source tags, device names only for other devices (Pixel 8), Filters has Kinds + Device only (53). `/` and Cmd+F open the top-bar search, Esc closes (50). Top-bar calendar (Cmd+G) shows dots and jumps to the chosen day (51, 52). "Today" pill shows when scrolled (54). "N new" pill: BLOCKED (needs a live incoming change while scrolled away; not reproducible in the mock). |
| 8 | Toasts | PASS | Ticking 5 Tasks: single toast, text goes "Completed ..." then "2 ... 5 Tasks completed", one line, Undo (30). Undo restores all five. A different action (Entry added) replaced the toast. Long title: one line, ellipsis (32). Error replacement and "N repeats skipped"/"moved" wording not exercised. |
| 9 | Top bar buttons | PASS | Home/Activity/Todo: [New entry N][New task Q] then search; Journal: [New task Q] + search + calendar; AI, Sync, Settings: neither. 01, 10-*. At 390px the buttons are hidden on phones. |
| 10 | New entry sheet, N and J keys | PASS | N on Todo/Home/Activity opens sheet "New entry" (40). Check -> toast "Entry added to Today" + Open; Open goes to /journal and the Entry is there (42). Esc saves + toast; empty Esc adds nothing (3 entries). Date chip to Wed 2 Dec, Cmd+Enter -> "Entry added to Wed 2 Dec" (43). J from Home goes to Journal; J on Journal focuses composer; Esc blurs; N on Journal focuses composer; Q opens Task quick add. |
| 11 | Empty states | PASS | Todo Today/Upcoming/Inbox: quiet grey line (30, 10-Todo). Sync Conflicts: EmptyState not in a card (04). Sync Conflicts/Resolved group labels with items: BLOCKED (no conflicts in mock). |
| 12 | Anything broken | see bugs | Console: only mock warnings (ViewTransition "skipped"/"timeout in DOM update", svelte `derived_inert`) and a stray Vite websocket error; no app errors. |

## Bugs

1. Activity day headings are not pinned while scrolling (spec L6). Steps: Activity, scroll the feed 900px. Expected: current day's heading pinned under the filter row like Journal. Actual: heading scrolls off, nothing pinned (54, 55). Likely: Activity/VirtualList wiring in `src/modules/activity/ActivityPage.svelte` vs shared day heading in `src/lib/ui`.
2. Sync Log: day heading has Today badge but no count, and is not pinned (56, 03). Likely `src/modules/sync/SyncLogPage.svelte`.
3. Top bar crowded at ~800px width on Activity and Todo (and Inbox): "New entry" and "New task" labels wrap to two lines and the page title truncates ("Acti...", "Inb..."). Screens 80-Activity-800, 81-Todo-800. Expected: buttons stay one line (or collapse to icons), title readable. Likely top-bar button styles in the module top-bar actions component (whitespace-nowrap / responsive hiding).
4. Activity (and Sync log) column text is 6-8px left of Journal's: day headings, times and counts start at x=419 vs Journal 425 (heading at 663 vs 655 in 2000px-wide screenshots 10-Journal vs 10-Activity); Activity search box and chips are at the Journal inset, so they misalign with the rows. Todo Done aligns with Journal. Likely the Activity/Sync row wrapper lacks the `px-2.5` inside the `-mx-2.5`.
5. Minor: Todo "All" view grouped by List shows the list label "Inbox 5" in sentence case with an icon (20-todo-All), not the Journal-style uppercase label with hairline used for smart groups (21). Spec L7 says group labels share the month-divider look.
6. Minor: Activity search view keeps an "Any date" date-range chip (50); spec L8b says "Any date" is removed (confirm whether the range chip label is meant to differ).
7. Minor: on 390px Activity, "14 changes" wraps to two lines next to the wrapped "Thursday, 3 December" heading (84-phone-activity).
8. Observation (likely mock): new Entries and Task completions made during QA did not appear in Activity (still "5 changes" today).

## Not verified
Real wide (>=1600px) window (built-in display is 1280 pt); N-new pill; Sync Conflicts/Resolved labels with data; Upcoming/Done day badges with data; Todo list-specific view; Task Quick add toast replacing/ error cases; phone long-press on Journal tab.
