# Module pager QA, 2026-12-07 (browser, branch feat/module-pager)

Setup: ego-browser on the built-in display (screen 1280x832 at x=1920; BenQ untouched), Vite on 47821, viewport 390x844 DSF 2 (`html[data-phone]` set), real CDP `Input.dispatchTouchEvent`. Desktop 1280x800 for item 16. AI and Sync enabled in Settings; walk is Home, Journal, Todo, AI, Activity, Sync, Settings. Web mock data resets on reload and the emulation resets between ego-browser scripts (sheets close with it), so each script re-applied it.

| # | Item | Result |
|---|------|--------|
| 1 | Fluid drag: current page follows the finger, neighbour is its real page beside it (slots `home`+`journal`, track `translate3d(-100px)` at a 100px drag; shots 01, 23, 36, 38) | PASS |
| 2 | 200px slow drag commits; 70-80px slow springs back; 60px burst flick commits (both directions); flick then reverse at release cancels; 25px does nothing | PASS |
| 3 | Ends: right drag 200px at Home moves 110px and returns; left drag at Settings likewise; no wrap | PASS |
| 4 | Start on task row, title, segment bar, day heading, empty space, tab bar all change Module; Todo view unchanged (Today and Upcoming return as left); week strip swipe moves Module, its next button still changes week | PASS |
| 5 | Vertical and slightly diagonal drag scroll natively, Module unchanged | PASS |
| 6 | Start at x=8, 20, 370, 382 does nothing; x=30 works | PASS |
| 7 | Focused Todo capture box and Journal editor: no movement; unfocused composer: no movement; More sheet, Lists sheet, Entry menu, task sheet, Quick add, Unsaved-changes dialog: no movement | PASS |
| 7b | Settings with unsaved changes: swipe springs back, dialog opens, Save then continues to the neighbour | PASS |
| 8 | Hold Todo tab (Quick add) and Journal tab then slide: no Module change; hold on task row then slide left: no change; hold on Journal entry then slide: menu stays, no change; row hold-drag reorders | PASS |
| 9 | Memory, Todo (All view, scroll 435): swipe away and back, tab round trip, More round trip all return to All at 435; Settings section (Navigation) and Home scroll (150) remembered; `?task=` sheet not reopened | PASS |
| 9b | Journal scroll is NOT restored (see FAIL 1) | FAIL |
| 9c | Tapping the active Todo tab scrolls to top, and also resets All to Today | NOTE (probably the existing tab action; confirm intended) |
| 9d | AI: a typed draft in the composer is lost on return. Conversation memory could not be judged, the mock has no Provider | NOTE / NOT TESTED |
| 10 | Home "Write" with Journal previously at scroll 0: Journal lands on Today (scroll 351) with the composer focused | PASS (but see FAIL 1: Journal always lands there) |
| 11 | Journal, Todo, AI, Activity by swipe, then three history.back: AI, Todo, Journal; forward works | PASS |
| 12 | prefers-reduced-motion emulated (`--dur` 0ms): page follows finger, commit settles within one 30ms sample. Normal motion not timed (WAAPI) | PASS |
| 13 | Drag ending over a tab does not tap it (Todo to AI, not Journal; repeated) | PASS |
| 14 | Undo toast dismissed by left, right and down swipe, Module unchanged | PASS |
| 15 | 14 swipes at 120ms gaps then a normal swipe: never stuck, transform empty; swipes during a settle are ignored. After a hold-drag released over the tab bar, swiping still works. No errors or console warnings | PASS |
| 16 | Desktop 1280: horizontal and vertical wheel, Shift+wheel over sidebar and Todo page do nothing to Module or Todo view; sidebar click plays `route-fade`; Todo bar and Lists menu work | PASS |
| 17 | Visuals: no double header, no blank flash, FAB travels with Todo, no wrong bar on neighbours (shots 36-38); no console errors | PASS |

## FAIL 1: Journal scroll position is never restored on return
Repro (phone): Journal; scroll the feed (set `scrollTop` 500, 0 or 300 on `[data-page-scroller="journal"]`, or drag); tap Todo; tap Journal (or swipe away and back).
Expected: Journal returns at the remembered position (plan Decisions item 6; plan line 123 allows it to be slightly off).
Actual: always 351, the Today landing, in all six round trips (tab and swipe).
Cause suspect: `createRestore` in `src/lib/router/page-scroll.ts` (lines 20-35) abandons when scrollTop differs from its own last write, and Journal's own "land on Today" scroll (`src/modules/journal/JournalPage.svelte`, VirtualList `scrollKey="journal"` near line 548) moves it first. Practical result: Journal has no scroll memory at all. Todo, Home, Settings do.

## Not judgeable here
True fps feel, haptic tick, Android edge-back, real touch inertia. Flicks were sent in bursts of 3-5 events (CDP latency makes slow-tail flicks fall below the 30px/80ms rule; that was the harness, the commit worked on every clean burst). Touch was real CDP; no synthetic pointer events were used. App Reduce motion setting not toggled, media emulation only.

Vite on 47821 killed (pgrep empty), ego-browser space finished.

## Re-QA (Journal restore)

Commit bd68502, same setup as above (ego-browser on the built-in display at x=1920, Vite 47821, 390x844 phone viewport, real CDP touch). The mock resets on reload, so the feed was filled with 15-19 Entries on Today (scrollHeight 1675-1822, max scrollTop about 1041). Screenshots: `r2-*.png`.

| # | Check | Result |
|---|-------|--------|
| A1 | Tab round trip Journal, Todo, Journal at scrollTop 0, 300, 500, 800, 1041 (each written via scrollTop): every one returned at the same value (shot r2-02) | PASS |
| A2 | Swipe away and back at 0, 300, 700, 1041: same value each time | PASS |
| A3 | More sheet to Settings and to Activity, then Journal tab, at 500 and 900: same value | PASS |
| A4 | history.back (Journal 650, Todo, Settings, back, back): Todo then Journal at 650 | PASS |
| A5 | Real touch drag scroll to 285, tab round trip and swipe round trip: 285 each time. Go-to-date to Dec 3 (position 0, Today pill shown): round trip keeps 0 and the pill | PASS |
| B | Fresh reload, 14 Entries added via N before the first Journal visit, first visit: lands at 351 with Today's header at the top (shot r2-08). Caveat: with the stock 4 Entries the feed does not scroll, so only this filled case is meaningful | PASS |
| C1 | Journal remembered at 800, Home, "Write": Journal at 351 (Today header y=72), composer focused (shot r2-04) | PASS |
| C2 | Journal at 0 far past (Dec 3), tap "Today" pill: 351 | PASS |
| C3 | Journal remembered at 1000, Activity row, detail sheet "Open": Journal at 351 with the Entry visible (shot r2-09). Caveat: that Entry is the first on Today, so reveal and Today landing coincide; a reveal of an older Entry was not tried | PASS (weak) |
| C4 | N (and the sheet) from Todo with Journal remembered at 700: opens the New entry overlay in place, adds the Entry, no navigation; Journal then returns at 700. By design N is an overlay and does not request a landing (`launcher.ts` only has compose and go-to-date), so the remembered position stays | NOTE |
| D1 | Slow 200px drag commits both ways; slow 70px springs back; 85-100px bursts commit both ways; Journal, Todo, Home, Settings rows of the walk all reachable | PASS |
| D2 | Scroll memory with a short viewport: Home 120, Todo (Today view) 60, Settings 100 each restored by tab, More and swipe round trips | PASS |
| D3 | No window errors or unhandled rejections in any script | PASS |

NOTE (harness, not judged a bug): 60-65px paced bursts (3 moves, 20-30ms apart) sometimes do not commit, in either direction (Todo right 8/8 and once Todo left, while Journal right and Todo left passed other times). Event timestamps show the velocity window gets 2 samples under CDP latency, so it falls below the 30px/0.35px-per-ms rule. Bursts of 85px or more committed 9/9. Real-finger flicks are not judgeable here.

No FAIL. FAIL 1 above is fixed. Vite killed (pgrep empty), ego-browser space finished.
