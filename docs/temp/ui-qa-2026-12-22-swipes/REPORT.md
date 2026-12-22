# Swipes QA, branch fix/swipes (web mock, ego-browser, built-in display)

Method: dark theme (Dark Reader locked), desktop 1240x684 window (not 1440x900: the window was not resized), phone = 390x844 touch emulation with an Android UA.
Wheel and touch input are real CDP events (Input.dispatchMouseEvent / dispatchTouchEvent) but arrive about 30 ms apart, not 16 ms, and the browser has no native scroll phases. Strokes are therefore heuristic-only here; the real app also gets Tauri scroll phases. A real trackpad is needed to be sure for T1, T6, S2, S3, S7, S8.

| ID | Result | Evidence | Screenshot |
|---|---|---|---|
| T1 | PASS | +x 40px stroke: Today to Upcoming; 60px stroke + 30 tail events: Upcoming to All (one); -x back one | T1a-after-stroke.png, T1b-after-long-tail.png |
| T2 | PASS | 8-12 px nudges: view unchanged, no residual transform | T2-nudge-mid.png, T2-nudge-after.png |
| T3 | PASS | Inbox -x and Done +x: stay, page follows ~40 px then springs back | T3-first-rubberband-mid.png, T3-last-rubberband-mid.png |
| T4 Reflections | PASS | period -x/+x with and without tail: one day per stroke; kind bar Day>Week>Month, clamps at ends | T4-reflections-*.png |
| T4 Settings | PASS | Appearance>General>Navigation one per stroke (also with tail), back one, nudge ignored, first-section -x stays | T4-settings.png |
| T4 Calendar | PASS | month popover: one month per stroke, tail ok, stops at max month | T4-cal-after.png |
| T4 Sync tabs | FAIL | long strokes step two tabs (Devices to Sync log, skipping Conflicts); see below | T4-sync-after.png |
| T5 | PASS | Home and Journal: +x and -x strokes with tails change nothing | T5-Home.png, T5-Journal.png |
| T6 | PARTIAL | 3 of 4 profiles gave two moves (abrupt 2nd push, slow-ramp 2nd stroke, 30 ms gap). The 4th (second stroke ramping 4,11,... straight out of a flat tail of 1 px, no gap) moved only one | T6-two-strokes.png |
| S1 | PASS | Alt keydown alone: no panel; Alt+J opens Journal | S1-alt-alone.png |
| S2 | PASS | 12/12 Alt+vertical strokes: panel (8 tiles, sidebar order Home, Journal, Todo, Reflections, AI, Activity, Sync, Settings), down = +1; long stroke + tail = +1. One run showed +2 on the first stroke (not reproducible, see note) | S2-panel-open.png |
| S3 | PASS | Alt + sideways: +x (left) = next, -x = previous | S3-sideways.png |
| S4 | PASS | 9 downs end on Settings (7), 10 ups end on Home (0); no wrap | S4-end.png |
| S5 | PASS | Todo > Upcoming, switch to Home, switch back: reopens /todo on Upcoming. Releasing with no move does nothing | S5-remembered-todo.png |
| S6 | PASS | Esc closes, stays on Module; stroke with Alt still held does not reopen; release + re-press + stroke reopens | S6-after-esc-stroke.png |
| S7 | PARTIAL | A 40-event tail attached to a stroke moves nothing more. A decaying tail that starts after a 400 ms gap, or a cold tail after Alt down, moves the highlight (the browser cannot tell it from a stroke without native phases) | - |
| S8 | PASS | Plain stroke + tail, Alt pressed mid-tail (3 variants incl. sideways): panel never opens, no navigation | S8-after.png |
| S9 | PASS | Task sheet open: Alt+scroll does not open it. Focus in Todo search input: does not open | S9-modal-open.png, S9-textfield-focus.png |
| S10 | PASS | pixel notch dy=100: one Module per notch (down, down, up); deltaMode lines (synthetic in-page events): one per notch, three notches = three | S10-notch.png |
| S11 | PASS (approx) | synthetic window `blur` event with panel open at Activity: panel closes and /activity opens. A real focus loss was not tried | - |
| S12 | PASS | Reduce motion on: panel opacity 1, transform none at first frame (normal: opacity 0, scale 0.96 rising); Todo stroke goes Inbox to Today with no slide states (normal slides ~300 ms). Highlight jump not measured frame by frame (transition duration is `--dur`=0) | S12-reduced-open.png |
| P1 | PASS | list drag: 15% (58px) and slow 10% spring back; 18.5% held springs back; 21.5% commits; 25% commits; fast flick commits; list follows with neighbour visible; rubber-bands at Home (82px for a 120px drag) | P1-25pct-mid.png, P1-rubberband-first-mid.png |
| P2 | PASS | View bar: finger left = next view, list and pill follow; 15% springs back, 25% commits; rubber-band at first and last (Upcoming is last on the bar); flick commits | P2-25pct-mid.png, P2-rubber-*.png |
| P3 | PASS | Reflections date row and kind bar: 15% springs back, 25% commits (Day/Week, day +/-1), ends hold. Date-sheet month grid: 15% springs back, 25% and a flick commit, rubber at Dec 2026, vertical drag unaffected. Content drag still moves Modules | P3-*.png |
| R1 | PASS | Wheel vertical + diagonal scroll works on Todo, Activity, Reflections, Settings, Home; phone vertical and diagonal touch scroll works | R1-phone-scroll.png |
| R2 | PASS | console.error/warn, window error and unhandledrejection hooked during phone and desktop batteries: none. Vite logs only "outside of Vite serving allow list" for the three @fontsource woff2 files (worktree node_modules symlink, not the branch) | - |
| R3 | PASS | Todo: arrows move the row focus, G U / G I switch views; Journal arrows move between Entries and composer; Reflections left arrow steps a day | R3-todo.png |

Light theme (once): switcher panel looks right (S-light-theme-switcher.png). Cosmetic: the highlighted tile name "Reflections" truncates to "Reflectio..." (bold + w-24 tile).

## FAIL: Sync tabs take two steps on a long stroke

Repro (needs the Sync Module on: Settings > Modules > Sync > Save; then use the sidebar, not a page reload, because the mock resets on reload):
1. Open Sync (Devices tab), wait 3 s.
2. Dispatch a sideways wheel stroke over the page body at (700,350): 30 events 16 ms apart, deltaX 2..32 rising and falling (about 600 ms, ~480 px total).
Expected: Devices to Conflicts (one tab).
Actual: Devices to Conflicts at ~240 ms, then Conflicts to Sync log at ~730 ms (two route changes). 3/3 with 30 events. A short stroke of 4 events (140 px, 50 ms) gave exactly one step 2/2. Earlier trials with 14-event strokes: 4 of 8 stepped twice, others no-oped (events prevented, no step).
Likely cause (code read, not edited): `SyncFrame` passes `id: 'sync-tabs'`, so every step remounts the page. The new `strokePager` instance starts with `initialStroke()` (lastT = -Infinity, committed = false), so the remaining events of the same physical stroke (and its momentum) look like a fresh stroke and commit again at 14 px. Todo, Reflections, Settings and Calendar do not remount, so they keep `committed` and are fine. Native phases would not help: the new instance has no phase state either.
Console output: none.

## Notes and approximations
- Needs a real trackpad to be sure: T1, T6, S2, S3, S7 (momentum detection), S8, S11 (real focus loss), and the Sync double step (real strokes are longer than 14 px for longer, so likely worse).
- S2: one early run (first stroke after an Alt+J test in the same session) moved Home to Todo (+2). 12 repeats and 5 more starts all gave +1, event gaps 15-39 ms. Not reproduced; possibly a stale model state after the Alt+J test.
- The window was ~1240x684, not 1440x900. Light/Dark/Reduce motion/AI/Sync Module settings were changed in the mock's localStorage for localhost:47830 and left with Dark theme, Reduce motion off, AI and Sync on.
- Phone date-sheet tests must run in one script round: re-applying device metrics between rounds closes the sheet (test harness artifact).

# Recheck 2026-12-22 (commits 4427ddcc Sync remount hand-over, 91de5251 wider tiles)

Same setup (Vite from the worktree on 47830, own ego-browser tab, built-in display, dark theme). Served code confirmed to contain the fix (`inFlight`/`inherit`).

Important harness finding: CDP-injected wheel events arrive 30-35 ms apart and, right after the first step (page remount and slide), stall with 65-69 ms gaps (`STROKE_GAP_MS` is 60). The reducer reads such a gap as a new stroke. Real trackpad events carry OS timestamps and have no such gaps, so for cases 1 to 3 I ALSO ran the strokes in-page as synthetic WheelEvents whose `timeStamp` is forced to a regular virtual clock (16 ms apart, immune to page jank). Both results are given.

| # | Case | Result | Evidence | Screenshot |
|---|---|---|---|---|
| 1 | Sync, 30 events 16 ms, ~480 px, x5 | PASS (virtual clock) / FAIL (CDP timing) | virtual clock: 5/5 exactly one step (Devices to Conflicts at ~190 ms, nothing later). CDP injection: 5/5 still Devices to Conflicts to Sync log (conflicts@~245, log@~740), with 66-68 ms event gaps measured at ~345-550 ms | - |
| 2 | Sync, 14 events x8 | PASS (virtual clock) / FAIL (CDP timing) | virtual clock: 8/8 one step, none swallowed. CDP injection: 8/8 two steps (log@~690-766), again with a 65-69 ms gap right after the first step | - |
| 3 | two quick strokes, second starts during first's settle | PASS | virtual clock, second stroke starting 80/80/100/120/150/150 ms after the first ends: 6/6 exactly two steps (conflicts@~180, log@~650-690), no swallow | R2-sync-after-two.png |
| 4 | highlighted "Reflections" full name | PASS | dark and light: label `scrollWidth <= clientWidth` for all 8 tiles, "Reflections" in full. Panel now wraps to two rows at 1240 px wide (Settings alone on row 2), looks fine | C4-switcher-dark.png, C4-switcher-light.png |
| 5 T1 | PASS (caveat) | virtual clock: Inbox to Today 6/6, long stroke + tail from Today to Upcoming 3/3 (one each). CDP injection: 3 of 10 strokes moved two views (same 65-69 ms stall artifact) | C5-T1.png |
| 5 T3 | PASS | Inbox -x stays on Inbox (CDP and virtual), page rubber-bands | C5-T3-rubber.png |
| 5 S2 | PASS | from Home: one stroke = Journal, long stroke + tail = one more (Todo) | - |
| 5 S6 | PASS | Esc closes, stroke with Alt held does not reopen, re-press reopens, release opens Journal | - |
| 5 P2 | PASS | slow 15% springs back; slow 25% left commits; 25% right commits twice to Inbox; rubber-band at first; flick commits. (A fast 58 px drag in ~100 ms commits as a flick by design: 0.58 px/ms over 0.35.) | C5-P2-25-mid.png |

Verdict: the Sync double step is fixed whenever event timestamps are regular (13/13 single steps, 6/6 deliberate doubles). The fix cannot be shown with raw CDP injection because the injector's own stall gaps (>60 ms) split a stroke; since the commit also now queues a stroke that "begins" during a settle, such a gap turns into a visible second step (before the fix it was swallowed). Watch item for a real trackpad: any pause above 60 ms inside one stroke, for example heavy page work after a step, would now produce a second step on Todo and Sync alike. Needs a real trackpad run on the Sync tabs and Todo views (long stroke with momentum) to be certain.
Left in the mock's localStorage: Dark theme, Reduce motion off, AI on (Sync on until the next reload).
