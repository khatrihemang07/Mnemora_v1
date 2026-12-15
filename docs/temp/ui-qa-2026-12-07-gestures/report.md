# Gestures QA, 2026-12-07 (browser only)

Setup: Brave "Agent Browser" profile, built-in display (screen 1366x768), viewport 390x844 (`html[data-phone]` set), touch via CDP `Input.dispatchTouchEvent` (flicks 120-180px over 150ms, 8 moves). Fresh sandbox data; I created lists Work and Errands and a few tasks.

| # | Item | Result |
|---|------|--------|
| 1a | Toast swipe left, right, down (bottom, Undo toast) dismisses it | PASS |
| 1b | Same for a minor toast | PASS |
| 1c | Sheet open, toast at top: left, right, up dismiss; down does not | PASS |
| 1d | Tap on toast body: Undo toast gone at 5.28s, minor at 2.25s (incl. exit anim) | PASS |
| 1e | Tap Undo undoes (task came back) | PASS |
| 1f | Desktop 1280: mouse drag right dismisses; hover pauses (>7s alive, gone 6.5s after leaving) | PASS |
| 2a | Tab bar flick: left walks Home, Journal, Todo, Activity, Settings; right walks back; stops at both ends | PASS |
| 2b | "More" lit on Activity and Settings | PASS |
| 2c | Thresholds: 50px ignored, 46px drift ignored, 40px drift and 65px work | PASS |
| 2d | Slide class plays (`view-slide-next` / `view-slide-prev`) | PASS |
| 2e | Plain tap navigates | PASS (but see FAIL 1) |
| 2f | Long-press 700ms: Todo opens Quick add, Journal opens New entry; no navigation | PASS |
| 2g | Flick ending over a tab does not also tap it (one step per flick) | PASS |
| 3a | Todo walk Today, Upcoming, Inbox, All, Done, Work, Errands, and back; stops at both ends; Module never changes; All/Done/Lists light the hamburger | PASS (title, segment bar, Upcoming day heading, All group label "INBOX", blank space each used) |
| 3b | Task row right swipe completes, left swipe opens When; view unchanged | PASS |
| 3c | Upcoming week strip swipe changes week (next, and back) | PASS |
| 4a | Vertical scroll in Todo (straight and diagonal) scrolls, no view change | PASS (smoothness is not judgeable synthetically) |
| 4b | Segment bar taps, hamburger sheet, More sheet | PASS |
| 4c | Vertical scroll in Journal | NOT TESTED (seed data too short to scroll) |

## FAIL 1 (bug): tap after a flick slides from the stale side
Repro: Home, flick left on the tab bar (Home to Journal), then tap the Home tab.
Actual: the Home page animates `view-slide-next` (the swipe's direction left over). Also tapped Home after a flick-right earlier and got `view-slide-prev`.
Cause: `routeSlide.dir` (src/lib/router/create.ts line ~36) is only reset in the wrapper `navigate`. Tab bar `<a href>` taps and other router links never go through it, so the last swipe's direction sticks until the next wrapper navigation.
Expected: tapped navigation uses the normal fade.

## Not driven / notes
- AI and Sync are not enabled in this sandbox, so the walk was Home, Journal, Todo, Activity, Settings; their ordering was not exercised.
- Today's OVERDUE group header was not tested (the only overdue-able task parsed to Dec 2027); day heading and list group label were.
- Screenshots 00-04 etc. in this folder. Vite on port 47821 killed (pgrep empty).

---

## Re-QA after review fixes (browser)

Setup as before: Brave "Agent Browser" profile on the built-in display (screen 1366 wide, window at x=0), viewport 390x844 DSF 2 with touch emulation, `html[data-phone]` set, real touch via `Input.dispatchTouchEvent` (flicks 120-200px over 150ms). The RouterOutlet class was read with a MutationObserver on added nodes (`route-fade` / `view-slide-*`). The sandbox store in the web build is in memory, so data resets on reload; I created tasks alpha/bravo/charlie/delta and lists Work and Errands. Screenshots are `r2-*.png` in this folder.

| # | Item | Result |
|---|------|--------|
| 1a | Flick Home to Journal (slide-next), tap Home tab: `route-fade` | PASS |
| 1b | Flick, More sheet, tap Activity: `route-fade` | PASS |
| 1c | Flick, `history.back()`: `route-fade` | PASS |
| 1d | Second flick still slides (next, next, then prev on a right flick) | PASS |
| 2 | Hold Todo tab 750ms (Quick add open), slide 100px left, lift: Quick add stays open, path stays `/`; same on Journal tab (New entry) | PASS |
| 3a | Undo toast, touchStart on it then `touchCancel`: gone at 5.57s; next toast gone at 5.29s | PASS |
| 3b | `visibilitychange` to hidden mid-touch (touch still down, and after touchEnd): gone at 5.50s / 5.62s; window `blur` mid-touch: 5.51s | PASS |
| 3c | Control: touch held 7s with no cancel keeps the toast paused (alive), then cancel closes it in about 5.2s | PASS (expected) |
| 4a | Flick, then focus Home tab and press Enter (>50ms later): navigates to `/` | PASS |
| 4b | Flick, then `tab.click()` on Todo: navigates to `/todo` (fade) | PASS |
| 4c | Flick whose finger ends over a tab: one step only, repeated; right flick likewise | PASS |
| 5 | Todo Today to Upcoming (inner `view-slide-next`), tab flick to Activity, flick back to Todo: only the outer `view-slide-prev` plays; the remounted inner wrapper has no class; Todo still on Upcoming | PASS |
| 6a | Swipe left on PageHeader action (Search tasks): view unchanged | PASS |
| 6b | Swipe left and right on the "Group: Priority" button: view unchanged, no menu | PASS |
| 6c | Swipe on title, segment bar, Upcoming/Today day heading text, All's INBOX label (a button), empty space below the column: view changes | PASS |
| 6d | Swipe on the text of a GroupHeader label ("COMPLETED TODAY", an `h2.contents`): view does NOT change | FAIL (see below) |
| 6e | Overdue actions | NOT TESTED (no overdue task possible in the sandbox) |
| 7a | Toast swipe at the bottom: left, right and down dismiss; up does not | PASS |
| 7b | Tab flick walk: Home, Journal, Todo, Activity, Settings, stops; back to Home, stops | PASS |
| 7c | Todo walk Today, Upcoming, Inbox, All, Done, Work, Errands and back; stops at both ends | PASS |
| 7d | Row right swipe completes a Task (view unchanged, Undo toast); row left swipe opens When | PASS |
| 7e | Week strip: left swipe shows 14-20 Dec, right swipe back; view stays Upcoming | PASS |

### FAIL 6d: swiping on a GroupHeader label's text does nothing
Repro: Todo, Today with at least one completed Task, so the "COMPLETED TODAY" label shows. Touch the label's text (x about 60, over the word COMPLETED) and flick 130-150px left.
Actual: view stays Today. The browser fires `pointercancel` right after `pointerdown` on the `H2` (browser takes the gesture as a native pan), so `swipeEnd` never runs. The same flick starting on the hairline part of the same label (x 200-360) works (Today to Upcoming).
Cause: `GroupHeader.svelte` renders the text as `<h2 class="contents">`. With `display: contents` the touch-action of the scroller/ancestors is not applied for a touch on that text. Confirmed by setting `display: inline` on the h2 in the live DOM: the same flick then changes the view (Today to Upcoming, pointerdown and pointerup, no cancel).
Scope: every GroupHeader label (Completed today, Priority groups, Overdue, "No date, in a List"), not GroupLabel with a button inside (All's INBOX) and not DayHeading.
Suggested fix: do not use `display: contents` on that h2 (for example `inline` or `class="inline"`), or give the GroupLabel itself `touch-action: pan-y`.

Also noted, no action: the review's "group header action button" is the Group/Sort button on the day heading; no GroupLabel actions (Overdue "Move all") could be exercised.

Vite on port 47821 killed (pgrep empty); the browser was closed.
