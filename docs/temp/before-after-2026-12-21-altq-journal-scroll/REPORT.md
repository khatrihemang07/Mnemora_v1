# Before/after QA: Alt+Q flash and Journal scroll drift

BEFORE = v0.2.37 (`Mnemora_v1-before`), AFTER = `Mnemora_v1` (v0.2.38 fixes). Web mock in the Brave "Agent Browser" profile, Vite on port 47830, window 1260 px wide at left=1920 (built-in display). Screenshots: `b-` BEFORE, `a-` AFTER, `p-` phone.

Setup notes
- `pnpm vite` in the -before worktree tried to run `pnpm install` and aborted (no TTY), so Vite was started as `node_modules/.bin/vite --port 47830` in each directory. `node_modules` is symlinked and was not changed.
- The mock's data lives in the page, so I did not reload between adding Entries and the drift test. The page is still redrawn on every visit (marker on the scroller element was gone after Todo and back), so the "starts from estimates" condition holds.
- Entries (identical on both): 7 on today (22, 1, 16, 18, 1, 25, 1 lines), long Entries (20 and 17 lines) on 18 and 19 Dec, and one Entry on each of 18 other days (2 to 16 and 22 to 28 Dec; 14 to 25 lines, or 1 line). Journal scrollHeight is about 20.8k px, with about 24 Pages.
- First try (only today plus 18 and 19 Dec, 6 Pages) did NOT drift on BEFORE: the whole feed is inside the render window, so every row is measured on the first frame. Drift needs more Pages than the window holds. Results below use the larger feed.

## Alt+Q (focus-release race)

| Where | BEFORE (v0.2.37) | AFTER (v0.2.38) |
|---|---|---|
| Journal, 10 attempts, still open after 1 s | 0 / 10 | 10 / 10 |
| Home, 5 attempts, still open after 1 s | 0 / 5 | 5 / 5 |
| Box ever appeared (MutationObserver) | 15 / 15 (opens, then closes at once) | 15 / 15 |
| Plain Q on Home, 3 attempts (BEFORE only) | 3 / 3 stayed open | - |

(Note: my first Home attempts used a wrong link selector and ran on the Journal. I redid Home properly on both builds; the table is the redo.) The race was not intermittent here: with agent-browser's synthetic key it failed every time on BEFORE.

## Journal drift (scroller `[data-page-scroller=journal]`, target N = 10102)

| Step | BEFORE scrollTop / scrollHeight | BEFORE top row | AFTER scrollTop / scrollHeight | AFTER top row |
|---|---|---|---|---|
| Set N, wait 1 s | 11025 / 16078 | 21 Dec, LONG-D line 1 (-865 px) | 10102 / 20789 | 18 Dec, OLD18 line 1 (-606 px) |
| Trip 1 | 9308 / 19018 | 16 Dec, D16 line 1 (-1011) | 10102 / 20789 | same as start |
| Trips 2 to 6 | 9308 / 19018 (all five) | 16 Dec, D16 line 1 | 10102 / 20789 (all five) | same as start |

BEFORE: scrollTop moved by 1717 px and the top row moved from 21 Dec to 16 Dec on the first round trip (heights shrank on redraw, then the measured values were saved). It then stayed at the new position for trips 2 to 6. Caveat: on BEFORE the set value was already adjusted (10102 became 11025) within 1 s as rows measured, so the "start" row is partly a post-correction reading. AFTER held 10102 exactly on all 7 readings.
Screenshots: `b-drift-start/trip1/trip6.png`, `a-drift-start/trip1/trip6.png`.

## Phone (Sandbox 0.2.38, 1080x2400)

Comparison is a pixel diff of the content area (y 200 to 2100) between screenshots. The app was resumed with a Task sheet open; I closed it with Back (3 times).

Settled flings (swipe 540 700 to 540 2000, 80 ms; waited until two screenshots 1 s apart matched, 1 to 3 s; then Todo, 1 s, Journal, 2 s):

| Trial | Reached | Return vs settled reference |
|---|---|---|
| 1 | 14/15 Dec | identical |
| 2 | 5/6 Dec | identical |
| 3 | 27/28 Nov | identical |
| 4 | 25 Nov (oldest end) | identical |
| 5 | 25 Nov (oldest end) | identical |

Trials 4 and 5 were at the end of the feed (fling did nothing more), so they prove little. 3 real trials are exact.

Immediate switch (no wait; ref = screenshot about 0.5 s after the fling, then Todo tap, 1 s, Journal tap, 2 s). The reference is mid-motion, so the comparison is ill-defined: the feed keeps coasting between the screenshot and the tap.

| Trial | Ref (mid-fling) | After return | Stable 1.5 s later? |
|---|---|---|---|
| m1 | 19 Dec, mid-Entry | 19 Dec header at top | yes |
| m2 | 19 Dec | 19 Dec header at top | not measured (screenshot truncated, an adb dropout) |
| m3 | 15 Dec | 13 Dec | yes |

Every return was a clean, stable position at or beyond the in-flight reference (further along the fling direction, as inertia would give). I saw no jump back toward newer Pages and no 1 to 2 Page error like the earlier capture. Honest limit: with the fling still moving, "where it was when I left" can't be pinned down, so I can't prove the saved position matches it. adb dropped for a few seconds twice ("no devices"); it came back by itself.

## Verdict
- Alt+Q: reproduced on BEFORE (0/15 stayed open, box visibly opened then closed), fixed on AFTER (15/15). Plain Q is fine on BEFORE.
- Journal drift: reproduced on BEFORE once the feed had more Pages than the render window (one round trip moved scrollTop 11025 to 9308 and the top row from 21 Dec to 16 Dec, then it held). Not reproduced with the short 6-Page feed. AFTER did not move over 6 round trips.
- Phone: settled returns exact (3 informative trials). Immediate-return trials showed no wrong-looking result, but are not conclusive. The earlier off-by-a-day-or-two capture did not recur.

## Cleanup
All Vite processes I started are killed (`pgrep -fl vite` is empty). The browser window stayed at left=1920 (built-in display) for the whole run (checked with Browser.getWindowBounds on both builds). Sandbox app force-stopped. Production `com.hemang.mnemora`, Sync/pairing and phone data were not touched; no install, clear or setting change. No repo files were edited, committed or switched; stray screenshots written by mistake into the -before folder were moved here (that worktree is clean).
