# Reflections page: web mock re-check (2026-12-17)

Branch `feat/reflections-page` at cc8b9b91, Vite on :5231 (killed afterwards, `pgrep -fl vite` empty), ego-browser on the Mac built-in display.
Desktop 1268x715; phone 390x844 via CDP device metrics + touch (must be re-applied every round, it resets). Light and dark. Dark Reader locked off with a `darkreader-lock` meta after every full load. Console hook (error/warn/onerror/unhandledrejection) installed right after each load, before any flow: it caught nothing at all (0 errors, 0 warnings) across every round. Screenshots `re-*.png` in this folder.

Not testable / limits: mock only; a full reload resets the mock (modules off, theme), so the first-time "Reflect so far" was seen on desktop dark, desktop light and phone light; phone dark only had Refresh. Synthetic keys stand in for phone swipes (not re-tested).

## Results

| # | Item | Desktop dark | Desktop light | Phone dark | Phone light |
|---|------|------|------|------|------|
| 1 | So far finishes, Refresh enabled, not stuck | PASS Day/Week/Month (03-05) | PASS (31) | PASS via Refresh (43) | PASS first-time Day/Week/Month (62) |
| 2 | Backlog progress, stop updates in place, Try again, Pause/Resume, View remove/Clear | PASS (10-12) | PASS (32-33) | PASS (45-49) | PASS (64-66) |
| 2b | Phone Backlog sheet: Clear and Pause visible without scrolling | n/a | n/a | PASS (48; buttons 816-844 px of 844) | PASS (66) |
| 3 | Cascade "Day 2 of 7"... advances | PASS Week "Day 1..5 of 6, Week 6 of 6" (14); Month So far "Day 1..10 of 11, Month 11 of 11" (05) | PASS (35) | not run (mock Month Oct is refused, see bug A) | PASS (61, 63) |
| 4 | Kind carry | PASS | PASS | PASS | n/a |
| 5 | Old URLs | PARTIAL, see below | | | |
| 6 | Phone Weeks strip on Month | n/a | n/a | PASS Dec (52), Oct (50), Nov (53): 3 columns, readable, no collisions | PASS (62) |
| 7 | Landing URL has `?kind&date` at once, Back leaves in one step | PASS (01) | PASS (30) | PASS | PASS (home link then Back returned to `/`) |
| 8 | Small print " · " | PASS | PASS | PASS | PASS |
| 9 | Picker arrows disabled at bounds | PASS Day, Week, Month (15, 16) | | PASS (54) | |
| 10 | Current period has no hollow mark | PASS (06, 15: 17 Dec only has the today ring, current week row unmarked) | PASS | PASS (52: 14-20 Dec unmarked) | |
| 11 | Week picker row marks | see opinion | | | |
| 12 | Parts-strip marks on phone | n/a | n/a | PASS (rings visible, 50) | PASS (63, filled and hollow clearly different) |
| 13 | Backlog line disturbance | see opinion | | | |
| 14 | Regression of original 1-10 | PASS (details below) | | | |

### Details

1. So far: Day, Week and Month each end as "So far · as of HH:MM · claude-haiku · Local AI Wrapper · Refresh", `aria-busy` 0, Refresh button enabled. Month first runs the missing-Day cascade, then finishes. No "Reflecting again..." left behind.
2. Backlog (Day picker, Make N missing in November/October, `failBacklogAfter(4)`): "Making 1 of 11" through "Making 4 of 11", then the same line changes in place (no revisit) to "Made 4 of 11 · stopped: The Provider could not be reached. · Try again · View". Try again resumes ("Making 5 of 11"), Pause gives "Backlog paused · 6 waiting · Resume · View", Resume continues, View lists rows, per-row remove works (count drops), Clear empties and the line disappears. Same on phone and light. Note after a failure-then-`failBacklogAfter(0)` Try again the line stayed "stopped" (expected, it fails at once).
3. Cascade: Week of 23 Nov (desktop) and 16 Nov (phone) show "Making Day 1 of 6..." to "Day 5 of 6", then "Making Week 6 of 6...".
4. Month Dec > W = week 30 Nov > M = December 2026 (OK). Day 9 Dec > W 7-13 Dec > M December > W 30 Nov > D gives Tue 1 Dec. Day 30 Nov > W 30 Nov > M December > W 30 Nov > D 1 Dec. Sensible, but the Day drifts one day (30 Nov becomes 1 Dec, the first Dec day of the week). Minor.
5. Old URLs: the redirect itself works. I recorded `history.replaceState` on a full load: `/ai?tab=reflections` becomes `/ai/reflections`; `...&reflection=day:2026-12-10` becomes `/ai/reflections?kind=day&date=2026-12-10`; `week:2026-12-07` becomes `kind=week&date=2026-12-07`; `reflection=nonsense` becomes bare `/ai/reflections`. But the code only rewrites on full load and in `navigate()`; I could not trigger `navigate()` with an arbitrary old URL from the browser (`pushState`/popstate and a clicked `<a href>` do not go through it and stay on `/ai?tab=reflections`). And after a full load the mock has AI off, so the final landing was Home, not the Reflections page. So the rewrite is verified, the landing on the page is not (BLOCKED by the module-off reset).
7. History: after Settings > Reflections (sidebar link) URL is `/ai/reflections?kind=day&date=2026-12-16`; `history.back()` returned to `/settings` in one step, forward returned.
9. Day: Next month disabled in Dec, Previous month disabled in Oct (earliest month); Week: same; Month: Previous/Next year both disabled (only 2026). Phone sheets identical (54).
14. Regression: sidebar order Home, Journal, Todo, Reflections, AI, Activity; AI page has no tab; `.` `w` `m` `d` and arrows work; picker opens with `/`; stale week 30 Nov shows "Records changed since this was made · Make again"; quiet Day 8 Dec shows "Nothing was written or done in this Day."; "Make a Reflection" on a missing period; menu "Reflection menu" has Make again, Ask about this (goes to `/ai`), Copy as Markdown (toast "copied as Markdown"), Make again re-makes; Home Next card link "Read yesterday's Reflection" goes to `/ai/reflections?kind=day&date=2026-12-16`; phone More sheet lists Reflections, AI, Activity, Settings.

## UX opinions

- 11 Week picker marks (re-17 desktop, re-34 light, re-54 phone): every day cell of a week row carries the same mark (filled = Week kept, hollow = can make), the current week row is unmarked, the selected row is tinted. It reads clearly and the state of a whole week is unambiguous, and not noisy in a mostly filled month. Where many weeks are hollow (November before backlog, re-17) it becomes a grid of 7 rings per row, which is the one place it gets busy. A single mark on the Monday cell, or a faint row tint, would be calmer; I would keep it as it is unless it is seen to be noisy on real data. It also differs from the Day picker only by the row highlight, so it is consistent.
- 13 Backlog line (re-10, re-11 desktop; re-46 phone): on desktop it is one quiet muted line under the pager and costs 28 px of layout shift when it appears or goes (content jumps down once, not per step). It does not disturb reading much, the spinner and numbers update without moving anything. On phone the failure line wraps to three lines (re-46): the reason on two lines, then a dangling "· Try again · View" with a leading separator, about 80 px of shift; that one does disturb reading a little. Suggest shortening the phone text ("Stopped after 4 of 22 · Try again") or dropping the leading dot on a wrapped line.
- Phone Backlog sheet: the pinned Clear / Pause bar sits flush against the bottom edge (816-844) and cuts the last row; add a little bottom padding / safe-area (cosmetic).

## Remaining bugs, ranked

A. Low, mock only: "Make a Reflection" on Month October is refused ("Nothing was written or done in that period", seen on phone, screenshot not kept) although the picker marks October as "can make" and the Day picker offered "Make 11 missing in October". Cause: the mock's "more than 60 days back" rule uses the period start; Rust refuses only a quiet period. Not an app bug but makes the cascade untestable on October.
B. Low: old-link landing could not be verified end to end in the browser (see 5); confirm in the real app (deep link or typed address with AI on).
C. Cosmetic: phone Backlog failure line wraps with a dangling " · " (re-46); phone sheet action bar has no bottom padding (re-48, re-66).
D. Cosmetic/judgement: Day to Week to Month to Week to Day drifts one day (30 Nov to 1 Dec).
E. Note: earliest Day/Week/Month the pager allows (1 Oct, 28 Sep week, October) are quiet periods ("Nothing was written or done in this Week") because the earliest record is 18 Oct; picker and pager agree on the bound, so by design.

No console errors or warnings in any round (hook installed before every flow).
