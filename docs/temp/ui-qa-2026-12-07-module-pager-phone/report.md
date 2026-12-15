# Module pager, device QA, 2026-12-07 (Sandbox debug APK, branch feat/module-pager)

Phone 10BD8H0UM50004X, 1080x2400, density 440 (DPR 2.75, so the 24px edge band is about 66 device px). Navigation mode: 3-button (`navigation_mode` 0, on-screen buttons). Driven with `adb shell input swipe`/`motionevent`. Evidence: PNG screenshots and `drag-slow.mp4`, `rec-normal-motion.mp4`, `rec-reduce-motion.mp4` in this folder; `logcat-final.txt`.

| # | Item | Result |
|---|------|--------|
| 1 | Mid-drag shows the neighbour's real content beside the current page (drag-slow.mp4 frames: Journal sliding out, Todo "Today" with its real rows sliding in; tab bar travels too). No blank neighbour, flicker or jump seen at 6 fps sampling | PASS |
| 2 | Slow 400-450px drag commits (>1/3 of 1080); slow 150-300px (to 800-1000ms) springs back (21/21). Flicks: see FAIL 1 | PASS slow, FAIL flick (harness-suspect) |
| 3 | Walk Home, Journal, Todo, AI, Activity, Sync, Settings; two more swipes at Settings stay at Settings; 15 swipes at each end stay at the end; no wrap | PASS |
| 4 | Right-drag starting on a task row, the title, empty space, the segment bar, the tab bar, a section header and near the FAB: all went to Journal (7/7). Today and Upcoming views unchanged after swiping away and back; swipe on the week strip pages the Module; week next tap changes week; Inbox segment and the lists menu taps work | PASS |
| 5 | Vertical and diagonal drags in Todo, Journal (to Oct 25 and back) and Settings scroll natively; Module never changed | PASS |
| 6 | Nav mode is 3-button, so there is no system edge-back gesture to test (gesture mode would need a system setting change). Starts at x=2, 10, 20, 55 (right) and 1078, 1065, 1030 (left) do nothing; x=70, 90 and 1005, 980 page. That is the 24 CSS px band (66 device px). No pager drag at the edges | PASS (gesture-nav not testable) |
| 7 | Todo capture box focused with keyboard up: left and right swipes do nothing (shots kb_todo*). Journal composer likewise (jc1-3). Closing the keyboard with Back leaves the field focused and the pager stays off (cursor still visible); tapping elsewhere (blur) makes paging work again | PASS (NOTE 1) |
| 8 | Lists sheet, More sheet, task sheet, task sheet "..." menu, Quick add: swipes do nothing underneath (shots sheet_swipe_*, m1-3, ts1-2, tm1-2, q1) | PASS |
| 9 | Hold Todo tab then slide left: Quick add opens, no paging. Hold Journal tab then slide: New entry sheet, no paging. Hold on a Journal entry then slide: menu, no paging. Hold on a Todo row then slide sideways: drag ghost with drop line, no paging; vertical hold-drag reordered Ship below Buy milk (y3.png) | PASS |
| 10 | Todo (Today, and Upcoming view), Journal scrolled far up (Oct 25), Home scrolled, Settings > Navigation section: all back after swipe away and back and after tab round trips. A closed task sheet is not reopened (ts4). Note the Todo and Home pages here are short, so their scroll test is weak | PASS |
| 11 | Fresh launch, Home to Todo by two swipes, Back, Back: Journal, Home; third Back leaves to the launcher | PASS |
| 12 | Completed a task, swiped the Undo toast left: toast gone, still on Todo (t12a-c) | PASS |
| 13 | 20 round trips (40 swipes at 100ms), then taps Todo and Journal worked; 15 fast swipes each way ended at More and then Home, screens clean, no half translation (rp1-3) | PASS |
| 14 | Settings > Appearance > Reduce motion (set and saved, then set back to off): page follows the finger, then jumps to the neighbour with no animated frames (rec-reduce-motion.mp4 last frame). Normal motion settle after release was not separable at 6 fps, so a comparison is not proven | PASS |
| 15 | Commit haptic NOT observed: `dumpsys vibrator_manager` shows entries only for Long-press haptics (my holds), none for 3 clean commits (23:19:55-23:20:00). Ringer mode is silent on the phone, but a dropped vibration would normally be logged as `ignored_for_ringer_mode` (earlier TICK entries on 12-04 are). `lightTick()` uses `navigator.vibrate(12)` | NOT OBSERVABLE / suspect (FAIL 2) |
| 16 | WebView console (Tauri/Console): only 10 CSP warnings ("Applying inline style violates ... style-src", from disclose-version and editor-core, at page load). No JS errors, no crashes, no AndroidRuntime FATAL | PASS (NOTE 2) |

## FAIL 1 (possibly harness): short flicks do not commit
Repro (Home, any Module):
`adb -s 10BD8H0UM50004X shell input swipe 700 1000 620 1000 100` (80px in 100ms, also 30/40/60px at 40-120ms).
Expected: commits (>=30px at >=0.35px/ms over the last 80ms). Actual: stays (0 of about 40 trials at 30-80px). At 100px: 100px/60ms 3/3, 120px/100ms 3/3, 250px/100ms yes, but 100px/100ms 0/3, 150px/100ms 0/3 (once 1/1 earlier), 100px/150ms 0/3 and once yes. Inconsistent, so it is not just a distance threshold. `input swipe` is the only injector available (raw `/dev/input` writes are SELinux-denied), and the browser QA also saw velocity-window sampling effects with synthetic input. Cannot conclude it is a real bug; a real finger flick of 40-80px needs a manual check. Code path: `releaseVelocity` in `src/lib/swipe.ts` uses samples only from the axis lock onward (8px) with `e.timeStamp` in `src/shell/PagePager.svelte`.

## FAIL 2 (suspect): no haptic on commit
Repro: swipe Home to Journal (`input swipe 300 1000 800 1000 250` at Journal, repeat); `adb shell dumpsys vibrator_manager | grep mnemora` afterwards. Expected a TOUCH/other vibration of 12ms from `lightTick()` (`src/lib/haptic.ts`, `navigator.vibrate`), actual none logged. Possible causes: Chromium WebView `navigator.vibrate` needs a sticky user activation (a drag with no tap may not have one), or silent ringer mode. Worth a manual feel-check on the phone.

## Notes
1. After Back hides the keyboard, the text field stays focused so the pager stays off until blur. Matches Decision 5 (focus-based), but a user might expect paging as soon as the keyboard is closed.
2. The CSP inline-style warnings are likely long-standing, not from the pager.
3. Hold on a Todo row near the top while a Journal edit was open: the first tap on a Journal entry opened its editor; a sideways swipe then closed it (no paging). Not investigated.
4. My own mistakes (tapping controls under an open Unsaved-changes dialog, which continued the queued navigation) were not app bugs.

## Smoothness (subjective, from recordings at 6-30 fps)
The page and its neighbour track the finger one to one, the neighbour is fully rendered (no blank frames), and the tab bar slides with the pager. No visible stutter or jump in the 2 s slow drags. Commit settle is fast. Rapid 40-swipe bursts never left the pager stuck or offset.

## Cleanup
Stopped the logcat I started; no screenrecord left on the phone; removed temporary phone files in /sdcard; only the Sandbox app was touched (installed, launched, force-stopped once). Reduce motion was restored to off. App data (a few test tasks completed, a task reordered) was left as is.

## Re-QA (flicks, haptic)
Fresh debug APK installed (`install -r`, Success), Sandbox only. Ringer mode `silent` (dumpsys vibrator_manager `ringerMode = silent`; `settings get global mode_ringer` = 0), `haptic_feedback_enabled` = 1 (read only). Driven with `input swipe` at y=1000, a page detector (title strip vs reference shots) after every swipe. Evidence: `r2-*.png`, `r2-logcat.txt`. (`r2-todo.png` is a truncated screencap, ignore.)

### 1. Flick matrix (Todo, commit rate of 3 trials; device px, CSS = px/2.75)
Forward = finger moves left (700 -> 700-d), back = finger moves right (300 -> 300+d). Results were identical in both directions except one cell.

| dist px (CSS) \ ms | 60 | 100 | 150 | 250 |
|---|---|---|---|---|
| 60 (22) | 0/3 | 0/3 | 0/3 | 0/3 |
| 90 (33) | 3/3 | 0/3 | 0/3 | 0/3 |
| 120 (44) | 3/3 | 3/3 | 0/3 | 0/3 |
| 150 (55) | 3/3 | 3/3 | fwd 1/3, back 2/3 | 0/3 |
| 200 (73) | 3/3 | 3/3 | 3/3 | 0/3 |

Every cell is explained by the rule: commit iff mean speed >= ~0.96 device px/ms (0.35 CSS px/ms) and >= 83 device px; 60 px is below the 30 CSS px minimum. 90/100 (0.90), 120/150 (0.80), 150/250 are below the speed floor. 150/150 = 1.00 is right on the line, hence mixed. So the old "100px/100ms 0/3, 150px/100ms 0/3" failures are fixed (150/100 now 6/6); the matrix behaves deterministically. PASS. Note: the task's expected ">= ~90 px at <=150ms commits reliably" does not hold for slow-ish combos below 0.96 px/ms (90px/100ms), which is by the stated thresholds, not a bug.

### 2. Slow drags
| Drag | Result |
|---|---|
| 250px/700ms (right and left), 300px/900ms | stay (3/3) PASS |
| 400px/700ms, three trials, both directions (400 > 360 = 1/3 width) | commit (3/3) PASS |

### 3. Haptic
| Check | Result |
|---|---|
| 4 forward commits (150ms swipes) | exactly 4 new entries from `com.hemang.mnemora.sandbox`, usage TOUCH, `performHapticFeedback(constant=4)`, played TEXTURE_TICK, state `finished` (really played, even with ringer silent) |
| 6 spring-backs (700px... 250px/700ms and 60px/150ms) | 0 new entries |
| 4 commits back | exactly 4 new entries |
| Todo long-press on a row (calls lightTick) | one TEXTURE_TICK (the app's) plus the system HEAVY_CLICK long-press haptic; menu opened |
PASS (FAIL 2 fixed). Completing a task (also lightTick) was not run to avoid changing data; the long-press path shares the same `lightTick` bridge call. Dump is a ring buffer of 70, so I compared entry sets, not counts.

### 4. Regression
| Item | Result |
|---|---|
| Walk Home, Journal, Todo, AI, Activity, Sync, Settings and back; extra swipes at both ends stay | PASS |
| 15 rapid swipes (60ms) forward ends at Settings, 15 back ends at Home, 15 alternating ends cleanly at Journal; never stuck, page detector matched a clean page each time | PASS |
| Vertical + slightly diagonal drags on Home scroll natively and the Module stays (`r2-home-scrolled.png`); Journal and Settings are too short on this data set to scroll | PASS (Journal/Settings scroll not testable) |
| Home scroll restored after Journal/other round trip (pixel diff 0.1 vs scrolled, 13.1 vs top) | PASS |
| Todo Upcoming view returned after swipe away and back (`r2-todo-after-return.png`) | PASS |
| Quick add sheet with keyboard up: left and right swipes did nothing (`r2-sheet-swiped.png`) | PASS |
| Todo row long-press opens the menu, no paging | PASS |
| Logcat: only 2 CSP inline-style warnings at page load (same as before); no JS errors, no FATAL | PASS |

### Remaining risk
Real-finger only: velocity sampling with irregular real touch timestamps and coalesced events (injected swipes are perfectly linear), the feel and strength of the tick, and flicks whose speed sits near 0.35 CSS px/ms (150px/150ms was mixed). No code-level failures found.

### Cleanup
No logcat/screenrecord/python processes left; removed `/sdcard/r2.xml`; the pre-existing `/sdcard/ui.xml` is not mine and was left. Scratch files were in the session scratchpad. App state: Quick add closed, one task menu closed; no data changed.

## Re-QA (smoothness)
Build with e92d153 installed (`install -r`, Success), Sandbox only, measured over CDP (`measure*.mjs`, rAF frame log + longtask observer, injected `input swipe`; 1 frame = 17 ms). Evidence: `r4-slow.mp4`, `r4-settle-sheet.png` (frames at 10 fps through a slow drag and settle: no blank or blink frame), `r4-logcat.txt`.

| Check | Baseline (r3) | Now |
|---|---|---|
| Drag start, neighbours armed (1.5 s after previous swipe; 6 swipes) | long task 71-109 ms, frame gap 67-100 ms | no long task in any gesture window; max frame gap in gesture +400 ms 33 ms (twice), else 17 ms; slots already 3 before the drag (2 at an end Module) |
| Commit settle | `+-200px` -> `none` in 2 frames | 18 frames of 17 ms: 199, 240, 281, 314, 336 ... 392.9 (width 393), then `none`; last step 0.08 px, no jump; slots steady |
| Spring-back settle (150 px / 500 ms, 4 trials) | same jump | 72 -> 57 -> 42 -> 30 -> 21 -> 15 ... -0.03 -> `none`, 16 frames, smooth |
| Screenrecord, slow drags + releases | n/a | no blank/blink at the end of settles (r4-settle-sheet.png) |
| Swipes 500 ms apart (alternating, 6) | n/a | max gap 17 ms, no long task, slots 3 |
| 10-swipe walk (Home to Settings and back 4, 1.5 s apart, 300 ms drags) | n/a | frames 1248, max 150 ms, p95 17 ms; the gaps >24 ms (33-150 ms, 6 of them 50-150 ms) all sit between swipes, matching the 6 idle long tasks 67-172 ms (arming mounts); none inside a gesture |
| Memory TOTAL PSS (fresh launch) | n/a | ~230 MB while loading (1 s), 267-273 MB idle with neighbours armed (before first swipe the armed state is reached within ~2 s so a pre-arm figure was not separable), 325 MB after 10 swipes (Graphics 101 -> 141 MB, Native 41 -> 48 MB, Java 15 -> 18 MB) |
| Reduce motion on | n/a | `--dur` 0s; drag follows (frames track the finger); release: transform goes 197 -> 393/`none` with no animation frames. Set back to off afterwards (`--dur` .14s) |
| Regression | | walk both ways and 9 extra swipes at each end stay (ends at `/settings` and `/`, no transform left); vertical drag scrolls Journal natively, Module stays; Todo "Upcoming" view returns after a round trip; keyboard up (AI textarea): left/right swipes did not page; one tick per commit (4 commits = 4 new `TEXTURE_TICK` entries, 3+3 spring-backs = 0); logcat has no FATAL, no Uncaught, no console errors |

### Findings
1. FAIL (suspected regression): Journal scroll is not restored on return. Repro: Journal, scroll down ~520 px, swipe to Todo, swipe back: scrollTop is 0 (also 0 while Journal is the off-screen neighbour; same slot and same scroller element persist, so the page is not remounted). Cause (suspected): neighbour pages now stay mounted, `watchScrollers` in `src/lib/router/page-scroll.ts` only restores when a scroller appears or its key changes, and something resets the scroller to 0 while it is off-screen, so there is nothing to restore on return. Todo view memory still works. Not checked against the pre-fix build (not available).
2. NOTE: a swipe that starts while the previous settle is running (~300 ms, `settling` returns early in `onpointerdown`) is dropped silently. Six 100 ms swipes issued ~150 ms apart gave 2 commits. Before the fix the settle was ~0.3 ms so nothing was dropped. Probably acceptable, but a fast flick-flick will now feel unresponsive.
3. NOTE: the idle arming mount is a single 65-243 ms long task, ~350-900 ms after a settle. A drag that starts in that window still hits it: in one rapid run the lock coincided with a 107 ms task and a 100 ms frame gap (first frame jumped to 198 px). Splitting the mount (one page, content in slices) would remove it.

### Cleanup
Forward removed, screenrecord ended, `/sdcard/r4-slow.mp4` removed, no node/logcat of mine left. Reduce motion restored to off. Phone ended on Home (the app was left running).

## Re-QA (catch, scroll, arming)
Build 64318bd installed (`install -r`, Success), Sandbox only, measured over CDP (`measure6/7.mjs`, rAF + longtask + pointer log) and on-device `cmd input swipe` scripts (a swipe 100 ms long, about 150 ms start to start). Evidence: `r5-walk10.*`, `r5-walk30.*`, `r5-rapid.*`, `r5-reduce.*`, `r5-catch-fwd6.mp4`, `r5-catch-rev.mp4`, `r5-logcat.txt`.

| # | Check | Result |
|---|---|---|
| 1 | Journal scroll, neighbour then return | PASS: 810 and 692 stay while Journal is the off-screen neighbour and after the swipe back; also after a Todo tab tap and a Journal tab tap (692) |
| 1 | Todo Today (57 px scroll), Settings > Appearance (256) | PASS: kept as neighbour and on return. Todo Upcoming view returns (page too short to scroll). Sync, Home: no scroller (content fits), not testable |
| 1 | Explicit landings | PASS: Home "Write" lands at the same Journal position (767, composer focused) from 692 and from 261; Journal "Today" pill 767 -> 810 (end) |
| 2 | Catch, 6 swipes 154-171 ms apart | FAIL: 6 pointerdowns, 3 commits (Home -> /ai), 3 `pointercancel`; 3 haptic ticks (one per commit). Same at 300 ms gaps (3 of 6). Every swipe that lands in a settle gets NAV about 7-12 ms after its down and `pointercancel` 18-28 ms later (timeline `0:down 114:up 176:down 183:NAV 201:cancel ...`), so the caught gesture is dropped, not continued |
| 2 | Catch reversing direction mid-settle | FAIL: same: forward commits, reverse swipe cancelled 11 ms after NAV, ends on the forward page |
| 2 | History after commits | PASS: 3 slow commits then Back x3 -> /todo, /journal, / |
| 2 | Blink at a catch (screenrecord, luminance spike scan) | none found in both clips (665-684 frames, no isolated spike) |
| 3 | 10-swipe walk (1.5 s apart, 300 ms): frames 1121 | max 183 ms, p95 17 ms; inside gestures max 183 ms, 9 frames > 24 ms; 5 long tasks 67-201 ms, ALL overlap a gesture (swipes 0, 1, 3, 7, 9); slots 2-3 (never 4) |
| 3 | 30-swipe walk: frames 3409 | max 133 ms, p95 17 ms; 11 long tasks 71-132 ms, all overlap a gesture; slots 2-3 |
| 3 | Rapid run (12 alternating, 550 ms apart, Journal/Todo) | max 50 ms, p95 17, 1 long task (64 ms, first drag); slots 2-3. With the page already mounted a drag is smooth; settles are 18 frames of 17 ms |
| 3 | Drag start with neighbours armed | no long task; the only drag-time stalls are mounts of a neighbour that was never armed (see below) |
| 4 | TOTAL PSS | fresh launch 20 s: 262 MB (Java 13, Native 41, Graphics 102); 50 s: 273 MB; after 10-swipe walk 290 MB; after 30-swipe walk 346 MB (Graphics 143); 30 s later 288 MB, 60 s later 288 MB: does not keep growing |
| 5 | Walk order and ends | PASS: Home to Settings and back, 4 extra right swipes at Home and 9 left at the Settings end stay, no transform left |
| 5 | Vertical scroll native; keyboard up; open sheet (Todo quick add); long press then slide | PASS: scroll moves the Journal and the Module stays; with the keyboard up (swipes at y 1300, 1000) and with the sheet open (left and right) the path does not change; hold 0.9 s then slide on a Todo row does not page |
| 5 | Reduce motion (app setting) | PASS: `--dur` 0s, transform `-183` -> `none` in one frame, no animation frames, no long task; set back (`--dur` .14s) |
| 5 | Logcat | no FATAL, no Uncaught; only the 14 known CSP "Applying inline style" console errors at launch (already in r2/final logs) |

### Findings
1. FAIL (catch is not a catch): a touch during a settle is cancelled by the platform right after the commit's `router.navigate` swaps the current page, so `onpointercancel` runs `abort()` on the gesture that `endSettle` had just begun. 6 swipes 150 ms apart give 3 commits, not 6; a direction reversal is lost. Suspected cause: the new gesture's pointer target is the page that the swap makes `inert` (`isLive` flips) or that `flushSync(shown = null)` re-renders, and Chrome sends `pointercancel`. Same result as the earlier "dropped" NOTE, now with a cause on the timeline.
2. FAIL (arming does not happen, Home never; others unreliable): on this phone `requestIdleCallback` deadlines are 3-11 ms about every 500 ms on Home and Journal (sampled: 4, 10, 5, 10, 5, 10, 3, 10, 7, 10 ms), always below `MIN_IDLE_MS` 20, and each re-request restarts the 3 s timeout, which therefore never fires (the `didTimeout` branch is unreachable while callbacks arrive every 0.5 s). At Home 50 s after launch only the Home slot existed (no Journal neighbour); on Journal after 21 s only Home (the earlier neighbour) was mounted, Todo never. So most drags still mount the neighbour inside the gesture: 5 of 10 (and 11 of 30) swipes in a walk had a 67-201 ms long task during the drag, the problem commit 64318bd set out to remove. Neighbours that stay mounted after a commit (the page just left) do make the next drag smooth, which is why the rapid alternating run is clean. Suggested direction: after N failed idle callbacks (or a total wait of ~3 s since the first request) mount anyway, i.e. keep the timeout from restarting.
3. NOTE: Settings with a draft (Reduce motion toggled) and a swipe away: the page slides fully to Sync, then the "Unsaved changes" dialog shows over Sync while the path is still /settings; Cancel returns, as designed.

### Cleanup
Forward removed (it also dropped by itself twice), screenrecord ended, phone files `/sdcard/r5-*` removed, no node or logcat of mine left. Reduce motion restored to off (saved). The app was left running on Sync. At one point the Gboard settings screen (Glide typing) came to the front during a swipe over the quick-add sheet; nothing was toggled, Back returned to the app.

## Re-QA (continuous, sliding window)
Build 070bc22 installed (`install -r`, Success), Sandbox only, CDP (`m8.mjs`: rAF frame log, longtask observer, pointer events, `pushState` hook = commit, MutationObserver on the track = slot mounts) with injected `cmd input swipe` (120 ms strokes, 550 px). Gesture window = pointerdown to settle end (up + 330 ms). Each run starts on Home after 3.5 s idle (3 slots), 5 forward + 1 back (ends on Activity). Evidence: `r6-i400-1.json`, `r6-walk30-1.json`, `r6-continuous-400.mp4`, `r6-contact-*.png`.

| Interval (actual down gaps) | Run | Commits | Cancels | Long tasks in gesture (ms) | Long tasks outside | Frame gap max / p95 in windows | Slots at down | Mounts inside drag | Idle (arm) mounts |
|---|---|---|---|---|---|---|---|---|---|
| 1000 (1019-1029) | 1,2,3 | 6,6,6 | 0 | none, none, none | 56/147/89, 140/84, 60/173/100 | 17/17 each | 3,4,5,5,5,4 | 0 | 5 |
| 700 (600-820) | 1,2,3 | 6,6,6 | 0 | none, none, none | 126/79, 126/91, 128/84 | 117/17, 116/17, 17/17 | 3,4,5,4-5,4-5,4 | 0 | 5 |
| 400 (408-429) | 1,2,3 | 6,6,6 | 0 | 112, 122, 109 | 79, 99, 75 | 116/17, 133/17, 117/17 | 3,3,3,4,4,4 | 3 (ai, activity, sync) | 2 |
| 250 (260-273) | 1,2,3 | 6,6,6 | 0 | 152, 129, 116 | 91, 81, 61 | 150/17, 117/17, 117/33 | 3,3,3,4,4,4 | 3 (same) | 2 |

Slots 1.5 s after the run: 5 (at Activity) in every run. At 700 and 1000 ms the window is always ready: no mount in a drag, no long task in a gesture; the long tasks outside are the arming mounts. At 400 and 250 ms the arming never runs between swipes (TOUCH_QUIET_MS 500 > the interval), so the distance-1 pages are mounted inside the drag (3 per run: AI, Activity, Sync), one of which costs a 109-152 ms long task and a 116-150 ms frame gap (the AI to Activity swipe, 3rd swipe; the frame freezes in the contact sheet `r6-contact-hitch.png`).

### Catch, reversal, haptic
| Check | Result |
|---|---|
| 6 swipes 159-175 ms apart x3 | PASS: 6 commits, 0 pointercancel, 6 ticks each; ends on Settings; mounts in drag 4, one 106-144 ms long task each, a 133 ms commit-frame gap in 1 of 3 runs |
| Reversal mid-settle (f,f,b,b,f,b and f,f,f,b,b,b at ~170 ms) | PASS: 6 commits each, ends on Home (correct), 0 cancels, no long task, max gap 33 ms |
| Haptic | 6 new entries per 6 commits (also in the 4 intervals); in the 30-walk only 22 new entries were counted for 30 commits (dumpsys is a 70-entry ring buffer, so not a valid count there) |

### Commit-frame cost (content-visibility hidden to visible)
In the 700/1000 ms runs (all pages armed, nothing mounted in drag) every commit frame gap is 17 ms and no long task touches a commit: 12/12 runs-commits clean. Commit-frame gaps of 33-133 ms only occur in runs where a page was also mounted in the drag (400/250/150 ms), the long task belonging to that mount. So hidden to visible is not measurably costly.

### Memory (TOTAL PSS, process had already served many swipes)
| State | PSS |
|---|---|
| Todo, 5 slots settled 3 s | 324 MB (Graphics 135, Native 51, Java 11) |
| After 30-swipe walk (500 ms apart, 20 mounts in drag, 7 long tasks 96-131 ms in gestures, 0 cancels) | 356 MB (Graphics 152) |
| 60 s later (on Settings, 3 slots) | 299 MB (Graphics 100): no growth |

### Scroll memory and landings
| Check | Result |
|---|---|
| Journal scrolled to 810, swipe to AI (Journal at distance 2, content-visibility hidden) and back | PASS: 810 held at distance 2 and after the return (sampled over time) |
| Todo Upcoming, swipe 2 away and back | PASS: Upcoming returns |
| Home "Write" | lands on Journal at 767 with the composer focused (same as r5); Today pill then goes to 810 (end, Today header visible): PASS |

### Regression
Ends rubber-band (3 extra swipes at each end: 6 commits then 0, no transform left): PASS. Vertical scroll native, module stays: PASS. Keyboard up (Journal composer): swipes did not page; composer focused with keyboard closed: did not page; Todo quick-add sheet: left and right did not page: all PASS. Todo row hold 1 s then slide: no paging: PASS. Tap at +200 ms into a settle (Todo to AI, tap on Upcoming): 0 clicks, Todo view unchanged: PASS. Reduce motion (app setting): `--dur` 0s, transform 205 to `none` in one step, no animation frames: PASS; set back to off (`--dur` .14s). Logcat (main, crash, system, filtered on chromium/mnemora errors): no entries; no FATAL.

### Findings
1. FAIL for "continuous Reels-smooth": from ~500 ms between swipes and faster, arming never gets a quiet moment (TOUCH_QUIET_MS 500, plus ARM_DELAY 250), so every new distance-1 page is mounted inside the drag: 3 of 6 swipes (400/250 ms runs) and 20 of 30 swipes (500 ms walk, 7 with a 96-131 ms long task + 100+ ms frozen frame). Seen in the screenrecord as a ~116 ms frozen frame at the start of the AI to Activity swipe. 700 ms and 1000 ms are perfect. Suspected cause: the touch hold-off defeats the sliding window exactly when swiping continuously. Direction: drop or shorten TOUCH_QUIET_MS and arm the one missing distance-1 page (the next in the swipe direction) right at commit (before the settle ends) / in the settle's own frames, or split the mount.
2. Arming mounts outside gestures are 56-173 ms long tasks (about 250-900 ms after a settle): harmless unless a swipe starts in them (that is the 700 ms case occasionally giving a 117 ms gap in 2 of 3 runs, long task 0 in gesture but a 117 ms frame gap in window).
3. NOTE: during testing the app process was force-stopped once at 10:49:40 ("stop by 10253" in am_kill, not a crash, no FATAL) and CDP forward dropped several times; not caused by my commands as far as I can tell (another actor on the phone?). The app came back with state kept.

## Re-QA (fast continuous, settle mount)
Build 92187f1 (APK of 10:57, `lastUpdateTime` 10:57:47, installed after the other session's pager-less build; `[data-pager-slot]` present in every block). Harness `r7-m9.mjs` / `r7-c9.mjs` (same as r6, plus classification: drag = pointerdown to pointerup, settle = up to up+330 ms, idle = rest). Injected `cmd input swipe`, 120 ms strokes, each run from Home after 4 s idle (3 slots). Evidence: `r7-*.json`, `r7rec400.mp4`, `r7rec250.mp4`, `r7-today-pill.png`.

Note: the app process was force-stopped by another actor twice during the session (10:58:29 and 11:00:45, `am_kill ... stop by <other uid>`), plus a CDP forward loss; no crash, no FATAL.

### 1. New build confirmed
Single swipe from Home (r7-single): 3 slots at pointerdown, 0 mounts in the drag, 1 mount 72 ms after release (slot count 3 -> 4), no long task in the drag. In every run below the count rises during each settle (e.g. 3,4,5,6,6,5 at the six downs).

### 2. Continuous runs (5 forward + 1 back from Home; 3 runs each)
| Gap | Commits | Cancels | Long tasks in drags | Long tasks in settles (ms) | Idle long tasks | Drag frame gap max / p95 | Slots at down | Mounts at drag lock | Mounts in settle |
|---|---|---|---|---|---|---|---|---|---|
| 250 | 6,6,6 | 0 | 0,0,0 | 144+95, 154+92, 141+90 | 0 | 33/33, 50/33, 50/33 | 3,4,5,6,6,5 | 0,0,0 | 5 each (+55..324 ms after up) |
| 400 | 6,6,6 | 0 | 0, 1 (52 ms), 0 | 152+80, 259+91, 147+80 | 0 | 33/17, 266/33 (one outlier, see below), 33/17 | 3,4,5,6,6,5 | 0,0,0 | 5 each |
| 500 | 6,6,6 | 0 | 0,0,0 | 149/62/80, 157/89, 149/94 | 0 | 17/17, 17/17, 17/17 | 3,4,5,5,5,4 | 0,0,0 | 5 each |
| 700 | 6,6,6 | 0 | 0,0,0 | 151/126, 147/63/134, 142/51/128 | 0 | 17/17, 33/17, 17/17 | 3,4,5,5,5,4 | 0,0,0 | 5 each |
| 8-walk 500 (6 fwd, 2 back) | 8,8,8 | 0 | 0,0,0 | 152/124, 144/132, 156/53/128 | 0 | 33/17 each | 3,4,5,5,5,4,3,4 | 0,0,0 | 6 each |
| 30-walk 400 (6f,6b,6f,6b,5f; ends Settings) | 30,30,30 | 0 | 0,0,0 | 7 per run: 76-169 ms | 0 | 100/17, 33/17, 33/17 | 3,4,5,6,6,5,4,4,... | 0 mounts in 30 drags, x3 | 20 each (+34..193 ms after up) |

Mount inside a drag: 0 in all 21 runs of this table (previous round: 3 of 6 swipes at 400/250, 20 of 30 in the walk). Idle (arming) mounts: 0, because every page is mounted in a settle now. The 100-266 ms drag gaps are single outliers: in i400-2 the 259 ms settle mount (Activity, 69 ms after release) overran into the next touch, and a 52 ms task landed in the next drag; in w30-1 one 100 ms drag gap. Haptic: ticks = commits in all runs except the 30-walks (22 of 30, the 70-entry dumpsys ring buffer).

The settle mounts are still 80-260 ms main-thread tasks (rAF gaps up to 133-167 ms inside the settle), now hidden behind the compositor slide.

### 3. Screenrecord (frame diff, 270x600 frames)
| Run | Frames | Frame dt in motion: median / p95 / max | Frozen stretches > 2 frames mid-motion | Blank / blink | Duplicate frames in span |
|---|---|---|---|---|---|
| 400 ms gap | 147 | 16.7 / 21.4 / 50 ms (one 50 ms gap at 1.83 s) | 0 (the 906 ms at 0.52 s is the idle before the first swipe) | none (luma 14.5-31.7, no isolated spikes) | 2 |
| 250 ms gap | 100 | 16.6 / 33.6 / 33 ms | 0 | none | 2 |

### 4. Catch, reversal
| Check | Result |
|---|---|
| Swipe at +60-110 ms into a settle (210 ms apart, x3) | PASS: 6/6 commits, 0 pointercancel; pointerdown lag 4-9 ms except one swipe per run at 81-95 ms (the down landed while the 150 ms settle mount was running); first pointermove lag 9-33 ms |
| 150 ms apart (strokes overlap, x3) | PASS 6/6 commits, 0 cancels; pointerdown lag 5-20 ms except one 131-142 ms (behind the settle mount); one run had a 56 ms task in a drag and a mount in a drag (slots 3,3,...) |
| First drag frame on a catch | Track jumps to the settle's end state: e.g. -338 px -> 0 (re-based) at +90 ms, i.e. about 54 of 392 css px (14 percent of the width) in one frame; by design (ADR, no blink) but visible in principle; no blank page |
| Reversal mid-settle (f,f,b,b,f,b and f,f,f,b,b,b at 200 ms) | PASS: 6 commits each, correct route sequence, ends on Home, 0 cancels, no drag long task |

### 5. Memory (TOTAL PSS)
| State | PSS |
|---|---|
| Settled, 5 slots (Activity), 4 s | 316 MB (Graphics 135, Native 47, Java 9) |
| 3 s after the 30-walk (3 slots, Settings), runs 1/2/3 | 347 / 352 / 353 MB |
| Same process, a few minutes later | 284 MB (no growth) |
| Fresh process after the other session's restart, Todo, then 3 min later | 298 -> 289 MB |

### 6. Regression
| Check | Result |
|---|---|
| Journal scroll across a walk | PASS: 841 before; Journal 3 away (unmounted) and back: 841 |
| Todo view kept | PASS: Upcoming selected, 2 away and back: still selected |
| Home "Write" | PASS: lands on Journal at 799 (Today), composer focused, keyboard up |
| Journal Today pill | PASS: 169 -> 841, Today header (`r7-today-pill.png`) |
| Haptic | one per commit (6/6, 8/8; 22/30 ring-buffer limit) |
| Back | PASS: closes the keyboard first; then steps Journal -> Home -> Journal (history, Modules) |
| Reduce motion (app setting, saved) | `--dur` 0s; 5/5 commits, no transform left (`none`), mounts 52-138 ms after release, none in drags, no long task in a drag; set back to off (`--dur` .14s) PASS |
| Keyboard up (Journal composer) | PASS: swipes left and right did not page; after Back (keyboard closed, composer still focused) it still did not page (as r6); Todo quick-add sheet not re-tested this round |
| Logcat | no FATAL, crash buffer empty, no chromium errors |

### Findings
1. PASS on the goal of the round: 0 mounts at drag lock and 0 pointercancels in 21 runs / 3 gap classes down to 250 ms and 150 ms catches; the 109-152 ms freeze inside a drag is gone (frame gaps in drags 17-33 ms, p95 17-33).
2. Remaining roughness (not FAIL): (a) rare overrun: a settle mount of 140-260 ms can still be running when the next touch lands (about +60-110 ms after release when swipes come every ~210 ms or faster), giving one 80-140 ms input-latency spike per run and, in 1 of 21 runs, a 100-266 ms drag frame gap (i400-2: the 259 ms Activity mount). Suspected cause: the AI/Activity/Sync pages are the heavy mounts (140-260 ms); splitting them would remove it. (b) A catch jumps to the settle's end in one frame (up to ~14 percent of the width at +90 ms).

## Pre-release smoke
Build: branch feat/module-pager HEAD 0a0d4ea, APK of 2026-12-08 13:10 installed with `install -r`; `[data-pager-slot]` present. Evidence: `r8-*` (screenshots, `r8-rec400.mp4`, `r8-rec250.mp4`). Harness: CDP-injected counters (pointerdown/up/cancel, pushState, slot mounts inside a drag, long tasks), `input swipe` 120 ms strokes from Home.

| # | Check | Result |
|---|---|---|
| 1 | Journal first visit after cold start | PASS. By swipe, by tab, and with Journal pre-armed 2 away (AI for 3 s, slots journal..sync, then 2 swipes back): all land on Today (scrollTop 850 = bottom, Today header + composer visible; `r8-j1-*.png`). |
| 2 | Journal return visit, Write, Today pill, Activity Open | PASS with a note. Scroll 369, Activity 3 away and back: 369. Today pill: 807 -> 850. Activity sheet "Open" on the 7 Dec entry: Journal at 850, entry visible (weak evidence, it is within the bottom viewport anyway). Home "Write": Journal scrollTop 807, composer focused (cm-content), keyboard up. Note: with the keyboard up the Today heading sits at y 643 css, below the visual viewport (544), so Today is hidden behind the keyboard and the "Today" pill shows (`r8-write.png`); same 807 value as r7. |
| 3 | Reversed flick (motionevent DOWN, MOVE +400, MOVE back past start, UP) | PASS. 3 trials from Todo/AI: no commit toward Journal; the fast variant committed in the final direction only (AI). 0 cancels. |
| 4 | Continuous 6 swipes, 400 and 250 ms | PASS (400 ms x2: 6/6, 0 cancel, 0 mounts in drag, slots 3,4,5,6,6,5; one 135 ms long task overlapping a drag in the 2nd run). 250 ms: 6/6, 0 cancel, 0 mounts in drag, but long tasks of 171/56/145 ms flagged inside drags, and screenrecord shows one 183 ms frame gap mid-motion at 1.76 s (400 ms recording: max 82 ms mid-motion; the 409/694 ms gaps are the idle before the first swipe). No blank frames (luma 14.5-31). Minor roughness, not a fail. |
| 5 | Catch, 6 swipes 150 ms apart | FAIL (intermittent). 4 runs: 6/6 once, 5/6 with 1 pointercancel three times (landed on /sync instead of /settings). Log of one failing run: `d 109 @371196, C 109 @371270` (cancel 74 ms into the 5th drag), with 2 slot mounts inside drags and a 156 ms long task in a drag. r7 had 0 cancels in 3 of 3 at 150 ms, so this is new or newly exposed. Suspect: a slot mount/DOM insertion or layout during a live drag (the 4460fe1 arming/refill fallback or the content-visibility change after 1.5 s armed) makes Chrome cancel the touch. 150 ms with 120 ms strokes is an extreme rate (the next touch lands about 30 ms after the previous commit), 250 ms catches did not cancel. |
| 6 | AI | PASS with a note. Provider is `fake-gem` (no service reachable), so no live stream; tested the failure state. Send fails -> "Connection failed" card. Follow-up failure: banner and conversation survive 2 away and 3 away (slot unmounted) and back. Note: the first failure in a fresh conversation (banner) was gone after a 3-away round trip (conversation text kept, banner not); not reproduced on the follow-up, possibly by design for an unsaved failed run. A draft in the textarea (typed "draft text") was lost after 3 away (kept at 2 away). |
| 7 | Reduce motion | PASS. Saved via Save bar: `--dur` 0s, `data-reduce-motion=true`; 6/6 commits, 0 cancel, slots at each down 3,4,5,5,5,4 (1.2 s gap); single swipe: slot count 3 -> 4 by 300 ms, transform `none`. Set back off: `--dur` .14s PASS. |
| 8 | Both-ways scroller, vertical, keyboard/sheet, haptic, Back, logcat | PASS. Injected 2000x1200 overflow box: horizontal swipes scroll it (scrollLeft 668, then back to 0) and do not page; vertical scrolls natively (166); a swipe outside it pages. Activity sheet open: swipe does not page; Back closes the sheet and stays. Composer focus (keyboard, and after Back) still blocks paging (as r6/r7). Haptic: 4 swipes = 4 new vibrator entries (70 ms each). Back steps Activity -> Sync -> Settings -> Sync (history). Logcat: no FATAL, crash buffer empty, only the benign "variations seed missing signature". |

Cleanup: CDP forward removed, phone temp files removed, no background processes. Reduce motion restored to off. The sandbox app was left running on Home/Journal.

## Re-check (caught settle refill)
Build: HEAD bf4380e, APK of 2026-12-08 13:26 installed with `install -r`; `[data-pager-slot]` present (3 slots on Home). Evidence: `r9-c150-*.json`, `r9-i250-*.json`, `r9-i400-*.json`, `r9-rec250.mp4`... (`r9rec250.mp4`), `r9-reduce.txt`. Harness as r8 (CDP counters, `input swipe` 120 ms strokes, from Home by tab) plus a requestAnimationFrame gap sampler running only while a pointer is down (adds a little load; gaps are rAF-to-rAF in drags). Slots are counted 2.5 s after the last swipe; all runs end on /settings (an end, expected 3).

| Gap | Run | commits | cancels | mounts in drag | long tasks in drag (ms) | rAF gap max / p95 (ms) | slots after 2.5 s |
|---|---|---|---|---|---|---|---|
| 150 | 1 | 6/6 | 0 | 0 | 145 | 50 / 33 | 3 |
| 150 | 2 | 6/6 | 0 | 0 | none | 50 / 33 | 3 |
| 150 | 3 | 6/6 | 0 | 0 | 159 | 150 / 33 | 3 |
| 150 | 4 | 6/6 | 0 | 0 | 148 | 33 / 33 | 3 |
| 150 | 5 | 6/6 | 0 | 0 | none | 50 / 33 | 3 |
| 250 | 1 | 6/6 | 0 | 0 | 158 | 150 / 17 | 3 |
| 250 | 2 | 6/6 | 0 | 0 | 154 | 150 / 33 | 3 |
| 250 | 3 | 6/6 | 0 | 0 | 145 | 133 / 17 | 3 |
| 400 | 1-3 | 6/6 each | 0 | 0 | none | 33 / 17-33 | 3 |

Two unsaved warm-up 150 ms runs (counters installed twice, first runs after install) gave 6/6, 0 cancels, mounts in drag 2 and 1 (one 61 ms and one 147 ms long task). Not counted above; the 5 measured runs had 0 mounts. r8 for comparison: 150 ms = 6/6 once, 5/6 with a pointercancel in 3 of 4 runs, 1-2 mounts in drags; 250 ms = 0 mounts, long tasks 171/56/145.

| # | Check | Result |
|---|---|---|
| 1 | 150 ms x5 | PASS: 30/30 commits, 0 pointercancel (r8: 3 of 4 runs cancelled), 0 mounts in drags (r8: 1-2). Residual: one ~145-159 ms long task inside a drag in 3 of 5 runs. |
| 2 | 250 / 400 ms x3 | PASS on commits/cancels/mounts (18/18, 0, 0). Long task 145-158 ms inside a drag in all 3 runs at 250 ms (r8: 171/56/145, unchanged), none at 400 ms. Screenrecord of a 250 ms run (`r9rec250.mp4`): active span 0.83-2.84 s, frame dt max 51 ms mid-motion (3 frame intervals; r8: 183 ms), p95 33 ms, median 17 ms, no frozen stretch >2 frames dropped, no blank frames (luma 14.5-31.4). The 341 ms is idle before the first swipe. |
| 3 | Window refills after each run | PASS: slots 3 two and a half seconds after every run (run ends at /settings, an end). Mid-window counts at each down show growth to 5-6 (e.g. 3,4,5,6,6,5). |
| 4 | Reduce motion on | PASS: saved via Save bar (`--dur` 0s). Home -> 3 single swipes: slots 4 (journal), 5 (todo), 5 (ai) already at 0.3 s and unchanged at 1 s. Set back off: `data-reduce-motion=false`, `--dur` .14s. |
| 5 | Sanity | PASS: Journal scroll 386; Activity 3 away and back: 386. Haptics: 4 commits = 4 new TEXTURE_TICK entries (~68 ms). Logcat: no FATAL, crash buffer empty; only platform noise (Invalid resource ID 0x0, BBinder_init). |

Verdict: check 5 (150 ms catch) now PASS; cancels and mounts-in-drag gone. Remaining minor: a ~150 ms long task inside a drag at 150-250 ms gaps (likely the commit/navigation work itself, not a mount), rAF gap up to 150 ms in some of those runs.
Cleanup: CDP forward removed, phone temp file removed, no background processes; reduce motion off; sandbox app left on Journal/Activity page.
