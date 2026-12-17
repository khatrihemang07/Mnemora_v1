# Reflections page: web mock UI QA (2026-12-17)

Branch `feat/reflections-page`, Vite on :5217 (killed afterwards), ego-browser on the Mac built-in display.
Desktop 1268x715 and phone 390x844 (CDP device-metrics + touch emulation, reset every round). Light and dark.

Caveats
- The QA browser has Dark Reader. It forces dark and rewrote colours (dark navy dots and buttons) until I added `<meta name="darkreader-lock">`; all light/dark judgements below are with it locked off (screenshots 40-44, 70-71). Early dark shots (03-36) are Dark Reader coloured.
- Every full reload resets the mock (modules go off again, theme resets), so I navigated in-app (sidebar, keys, `history.pushState`+popstate).
- Console: a hook (error/warn/onerror/unhandledrejection) was installed late (from the phone Week test on); it caught nothing. Earlier flows were not hooked, so console is only partly verified.
- Not testable here: long-verdict truncation (mock verdicts are one short line), the 01:00 landing rule, the keyboard-hides-kind-bar behaviour, real two-finger Mac trackpad (I sent synthetic wheel events).

## Summary

| # | Item | Result |
|---|------|--------|
| 1 | Navigation (sidebar order, highlight, R key, palette, More, tab bar) | PASS |
| 2 | Landing at last finished Day | PASS on content, FAIL on URL (no `?kind&date` until first move) |
| 3 | Kind switch carries date, D/W/M, Back | PASS with a FAIL: Week to Month uses the week's Monday (BUG 4) |
| 4 | Pager, keys, `.`, `/`, bounds, T/G | PASS (keys with picker/menu open and in the palette input do nothing; typing in a page text input not available to test) |
| 5 | Picker (Day/Week/Month, label and icon, Popover/Sheet, range) | PASS, minor FAIL: prev-month not disabled at the earliest month |
| 6 | Make missing, confirm, Backlog line/View/Pause/failure/Try again | PARTIAL: line goes stale (BUG 2), confirm >40 BLOCKED (unreachable with mock data), rest PASS |
| 7 | Document states | PARTIAL: So far stuck "Reflecting again…" (BUG 1), cascade progress only shows step 1 (BUG 3); stale, quiet, kept, memory PASS; reload-loses-it PASS by construction (reload resets all) |
| 8 | Parts strip | PASS desktop; FAIL on phone for Dec Month strip (labels collide, BUG 6) |
| 9 | Menu: Make again, Ask about this, Copy as Markdown | PASS |
| 10 | Old links | FAIL for plain URLs `/ai?tab=reflections...` (BUG 5); Home card PASS; AI page has no tab PASS; `mnemora://` not testable in a browser |
| 11 | Phone | PASS (bar position, pager row, swipes both, toast above bar, doc swipe walks Reflections to AI, sheets); keyboard-hide BLOCKED |
| 12 | UX quality | see lists below |

## Real bugs (ranked)

### 1. High: So far leaves the page stuck in "Reflecting again…", Refresh disabled
Steps: Day 17 Dec (or Week/Month current) > Reflect so far > result appears.
Expected: the small print reads "So far · as of 13:54 · Refresh" and Refresh works.
Actual: stays "Reflecting again… ·So far · as of 13:54 · …", body dimmed, `aria-busy=true`, Refresh disabled. Clears only after leaving the page and coming back.
Screenshots: 09-sofar-day.png, 64-phone-sofar-result.png.
Likely: `makeSteps` in `src/lib/ipc/mock-reflections.ts` does `break` for the target when `keepTarget` is false and then sets `making = null` without `announce()`, so the status query keeps `state: making` for the target. (Check the Rust side emits a final idle event too.) Also same file ReflectionView.svelte line ~198 shows the status via `working`.

### 2. High: Backlog status line does not update when the Backlog stops
Steps: `__reflectionsMock.failBacklogAfter(9)`, Make 12 missing, wait.
Expected: "Made 9 of 12 · stopped: The Provider could not be reached. · Try again · View".
Actual: stays "Making 9 of 11 · Pause · View" with spinner indefinitely; correct text only after navigating away and back (30-backlog-after-revisit.png vs 29-backlog-state.png). Pause and Try again themselves work.
Likely: `ReflectionsHost.svelte` event handler: a `made` event invalidates `aiKeys.reflections`, a prefix of `aiKeys.reflectionStatus`, so a late refetch result overwrites the newer `setQueryData` status from the final event (race). Same root cause probably explains bug 3.

### 3. Medium: cascade progress shows only "Making Day 1 of N…"
Steps: Week 16-22 Nov > Make a Reflection (6 missing Days).
Expected: "Making Day 1 of 6…", "Day 2 of 6…", ... 
Actual: "Making Day 1 of 6…" for about 1 s then "Reflecting on 16–22 Nov…" for the rest (sampled every 250 ms). Screenshot 19-week-cascade-progress.png. Same likely cause as bug 2 (status overwritten by invalidate after each `made` event); `reflection-period.ts::cascadeProgress` is fine.

### 4. Medium: D/W/M round trip drifts a month
Steps: Month December > W (gives week 30 Nov–6 Dec) > M.
Expected: December (6 of the 7 days are in December; the Month strip itself lists that week under December, i.e. it uses the Thursday rule).
Actual: November 2026 (the carry uses the week's Monday). Seen on keys and on the phone bar swipe (Week 30 Nov > Month = Nov, 56-phone-after-barswipe.png). Also Month > Week > Day lands on 30 Nov rather than a day of the original month.
Likely: kind-carry helper in `src/modules/ai/reflection-period.ts`.

### 5. Medium: old web links are not rewritten
Steps: open `/ai?tab=reflections` or `/ai?tab=reflections&reflection=day:2026-12-10` (typed address or in-app navigation).
Expected: ends on `/ai/reflections?kind=day&date=2026-12-10`.
Actual: stays on the AI page (no tab) with the plain composer. Only the `MOVED` map in `src/lib/router/redirects.ts` (`/sync/activity`) exists; `links.ts::aiLinkPath` handles `mnemora://` deep links only (not testable in a browser). Home's Next card link PASS (opens `/ai/reflections?kind=day&date=2026-12-16`).

### 6. Low-medium: phone Month strip labels collide
December 2026 Month on 390 px: "30 Nov – 6 Dec7–13 Dec" and "21–27 Dec28 Dec – 3 Jan" touch with no gap, strip runs edge to edge (50-phone-light-month.png). Likely `ReflectionParts.svelte` (needs min gap, ellipsis or horizontal scroll).

### 7. Low: landing URL has no params
`/ai/reflections` (sidebar, R, palette) shows Day at the last finished Day but the address stays bare until the first step/kind change. Plan: `?kind=day&date=…`. A reload or a copied link would work anyway (same default). Likely `ReflectionsPage.svelte` (writes the URL only at line ~117 on moves).

### 8. Low: small-print separators lose their spaces
"Reflecting again… ·So far · as of 13:54 ·claude-haiku · Local AI Wrapper· Refresh" (and "Updated Thu ·claude-haiku"). Whitespace collapsed next to the `{#if}` blocks at `ReflectionView.svelte:198`.

### 9. Low: picker's previous-month arrow stays enabled at the earliest month
Day picker lets you walk to Sept/Aug 2026 where every day is disabled (14-picker-oct.png). Next-year arrow in the Month picker is also enabled at the current year.

### 10. Low: phone Backlog sheet buries Clear and Pause
With 20+ rows the footer (Clear, Pause) is below the fold of the Sheet (60-phone-backlog-view.png); they should be pinned.

## UX suggestions (not bugs)
- Today and the current Month/Week show a hollow "can be made" dot in the pickers and Month strip, but cannot be made (they offer "Reflect so far") and are not in the "Make N missing" count. Use no dot or a distinct "so far" mark.
- "Make N missing" counts periods; the request count for the >40 confirm is different. >40 could not be reached with the mock (60-day record window; October Month gave 1 added, no dialog), so the Dialog is BLOCKED/unverified.
- Backlog total changes (23 shown, then "of 22"; "of 12" then "of 11") when quiet or already-made items are dropped; counts look jumpy.
- Backlog line appearing pushes the whole document down (layout shift, 26-backlog-started.png).
- Parts-strip dots are very small (about 4 px); hard to tell filled from hollow on phone.
- Month strip skips boundary weeks with one day in the month (Nov shows 2–8 to 23–29 only), so 26 Oct–1 Nov and 30 Nov–6 Dec are unreachable from November; Dec shows both partial weeks. Consistent with a Thursday rule but surprising.
- "Updated Thu" for a Reflection updated today reads oddly; "today" would be clearer.
- Toast ("Reflection copied as Markdown") sits over the composer's send button on the AI page.
- The page header ⋯ disappears in So far and quiet-day states (ok, but there is no Copy/Ask there).
- Quiet day gives no ⋯; fine.

## Checklist evidence

1. PASS. Sidebar order Home, Journal, Todo, Reflections, AI, Activity, Settings. `aria-current=page` only on Reflections at `/ai/reflections`, only on AI at `/ai`. R from Home, Journal, Todo opens Reflections. Palette: "Open Reflections… R" and "Go to Reflections" (36-palette.png). Phone More: Reflections, AI, Activity, Settings (51-phone-more.png). Settings > Navigation offers "+ Reflections"; after Save the tab bar is Home, Journal, Todo, Reflections, More and its href remembers the last kind/date (54-phone-tabbar-with-reflections.png). The sidebar link opens the bare default (no memory), the tab bar link resumes.
2. Content PASS (Wed 16 Dec, 03-landing-desktop-dark.png). URL FAIL, see bug 7.
3. PASS: Day 9 Dec > W gives 7–13 Dec (04) > M gives December 2026 (05) > W gives 30 Nov–6 Dec > D gives Mon 30 Nov. History length stayed 7 through all moves; `history.back()` went to `/ai` (previous page), forward returned. D/W/M keys work. Drift: bug 4.
4. PASS: ←/→ step; forward disabled at Thu 17 Dec / current Week / current Month (06, 07). `.` goes to current of each kind. Back disabled at Thu 1 Oct, week 28 Sep–4 Oct, October 2026 (earliest record 18 Oct, so the earliest month rule). `/` opens picker. With the picker or ⋯ menu open, W and ← did nothing. D/W/M/. typed into the ⌘K input did nothing. T goes to Todo, G then Y goes to Activity. Typing in a text field on the page itself was not testable (page has none).
5. PASS: opens from label and calendar icon (desktop Popover 11, phone Sheet 58). Day grid: filled (kept), hollow (can make), none (quiet: 4 and 8 Dec); future days disabled. Week picker highlights whole week row, dot on Monday (15, 41). Month picker: 12 months, year ‹ ›, Jan–Sep disabled, Oct hollow, Nov filled, Dec hollow (25). Picking navigates and closes. Esc closes. FAIL minor: bug 9.
6. Footer "Make 9 missing in December 2026", Nov count 23 then 12 after I made some; Month footer "Make 1 missing in 2026". Queue shows "Making 1 of 12 · Sun 1 Nov · Pause · View" (26), toast "12 added to the Backlog". View lists rows (Making now / Waiting, remove x per row, Clear, Pause/Resume) (27, 31, 33). Pause gives "Backlog paused · 2 waiting · Resume · View" (32). Remove and Clear work. `failBacklogAfter(9)` gives "Made 9 of 12 · stopped: The Provider could not be reached. · Try again · View" but only after leaving the page (bug 2). Try again resumed ("Making 10 of 12"). >40 confirm BLOCKED.
7. Kept Reflection shows verdict, body, Next, Sources, small print (03). Stale Week 30 Nov: "Records changed since this was made · Make again" (16); Make again works and clears it. Quiet: "Nothing was written or done in this Day." (21). Past period without one: "Make a Reflection" (13, 18); cascade progress bug 3. Current: "This Day is not over yet. Its Reflection is made once it ends." + "Reflect so far", result "So far · as of HH:MM" + Refresh, no Next (09), kept when stepping away and back (verified). Stuck state: bug 1.
8. PASS: Week strip 7 days with dots, tapping Wed goes to that Day (kind=day&date=…); Month strip lists weeks; Day shows "Week of 14 Dec ›". Phone strip collision: bug 6.
9. PASS: Make again, Ask about this (opens `/ai` with "About my Reflection for Wed 16 Dec:" in the composer, 24), Copy as Markdown (toast).
10. See bug 5. AI page shows no tabs.
11. PASS: kind bar at the bottom above the tab bar (55, 57), pager row at the top. Swipe on the kind bar moves Month to Week and back to Month; rubber-bands at the end. Pager-row swipe right = earlier, left = later. Document swipe left moved to `/ai` (walk Reflections then AI). Toast sits above the kind bar (59). Sheets for picker and Backlog. Keyboard-hide BLOCKED. Mac trackpad (synthetic wheel): one step per 10-event gesture, Shift+scroll nothing.
12. Layout in light and dark is tidy and consistent with the Journal look; focus ring shows on the picker title; no truncation problems seen with the mock data. Bugs and suggestions above.

## Screenshots
All in this folder. Key ones: 03 landing, 06/07 current periods, 09 So far stuck, 11/15/25 pickers, 16 stale, 19 cascade, 26/27/29/30/31/32 Backlog, 40-44 light, 50-64 phone, 70-71 dark without Dark Reader.
