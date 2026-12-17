# Reflections page: Android final smoke (2026-12-17)

Branch `feat/reflections-page` at 236dd434 (merged with main v0.2.27). Phone 10BD8H0UM50004X, Sandbox only. `make android-sandbox` (one build, about 4 min) installed over existing data. Wrapper on :8080 via `adb reverse` (removed at the end, with the CDP forward). Screenshots `android-final-*.png`. Theme and tab bar untouched. No app code changed.

Side effect on Sandbox data: to get a missing Reflection I wrote one Journal Entry ("QA test entry delete me") on Fri 13 Nov, then deleted it. Its Day Reflection (13 Nov) was made by the Backlog and remains (the Day picker in November shows it). No Tasks changed (date sheet cancelled with Back, still 11 Dec).

| # | Item | Result | Evidence |
|---|------|--------|----------|
| 1 | Todo View bar | PASS (squish at the Upcoming end not seen) | Taps Inbox, Today, Upcoming change view (DOM h1). Swipe left Today to Inbox; swipes right Inbox to Today to Upcoming. A further swipe past Upcoming opened the "Views and Lists" sheet (seen on screen; that screenshot was deleted by mistake; closed with Back). Pill squished at the Inbox end mid-drag (05-squish-inbox-end). The squish at the Upcoming end was not captured because the sheet opened. A body swipe left on the Todo list changed Module to Reflections (06) |
| 2 | Todo date sheet | PARTIAL / FAIL on size | Layout sane: Today/Tomorrow/Weekend/Next week/No date rows 52 px, Add time/Repeat 50, Save 75x44, "Back to the top" 44x44 (32). The scrolling week calendar has no arrows; its day cells are 52x38 px, below 44 (rows are 38 tall, 2 rows visible). Cancelled with Back, date still 11 Dec |
| 3 | Reflections kind bar, pager, body swipe | PASS | Tap Week, Month, Day change kind (07). Bar swipe right Day to Week to Month, left back to Day (08 shot taken, URLs checked); at the Day end a further swipe stays. Pager row swipe left = next Day (16 to 17), right = previous (09). Body swipe left goes to /ai, right returns |
| 4 | Picker sheet touch targets | PASS (measured) | Day picker: header month button 273x44, Previous/Next 44x44, day cells 51x44. Month grid: header 273x44, year arrows 44x44, month cells 119x44. Week picker: all 44 (no element under 44 in the dialog). Month picker: arrows 44x44, month cells 118x44. "Make 1 missing in November 2026" 368x44 (22). Layout intact in all (10, 12, 13, 14, 22). The Make N missing button only appears when a period is missing, so it was seen once, after the test Entry |
| 5 | Provider unreachable then restored | PARTIAL: line PASS, auto-resume FAIL | Unreachable: ONE line "Waiting for Local AI Wrapper . 1 . Pause . View" (23), no duplicate. After `adb reverse` restored at 15:42:39 it stayed "Waiting" for 4 min (polled every 5 s until 15:46:36 and a check at 15:47:36), although the loop's retry is meant to be 60 s (`BACKLOG_RETRY`). Pausing then Resume worked at once ("Making 1 of 1", Reflection made at 15:48:20), so the Provider was reachable all along. See bug 1 |
| 6 | Kind carry | PASS | Day 30 Nov, Week (kind=week&date=2026-11-30), Month (2026-12-01 = December), Week (2026-11-30), Day (2026-11-30) |
| 7 | Backlog line Pause/View | PASS | Pause 44x44 and View 44x44 (x 255 and 315, y 148); also Clear and Pause/Resume in the View sheet are large (24, 25). The line has no "Try now" while Waiting and not paused |

## Remaining bugs, ranked

1. MEDIUM: Backlog does not resume by itself when the Provider returns (re-confirmed, same as the previous run; waited 4+ min, one tap on Pause then Resume fixes it). With no "Try now" shown in the plain Waiting state, the only manual way out is Pause then Resume. Look at the retry in `src-tauri/src/ai_reflections.rs` (`next_sleep`, `Retry::BacklogWaiting`, 60 s) and whether the loop thread is re-armed on the Android side.
2. LOW-MEDIUM: Todo date sheet week-calendar day cells are 52x38 px (under 44). Not in the picker Calendar that was fixed, so possibly outside the refactor's scope.
3. LOW: when the Backlog is paused while waiting, two lines show ("Backlog paused . 1 waiting . Resume . View" and "Waiting for Local AI Wrapper . Try now" (25)); one would do.
4. NOTE: Make again on Day 30 Nov while the Provider was unreachable showed no toast or line within 2 s (17); I did not see what happened, so I cannot say it is a bug.

## Console and logcat

JS hook (error, warn, unhandled rejection): no entries at all through the run. Logcat: only the known CSP "style-src inline style" errors (disclose-version, editor-core) and one CSP "connect-src" block caused by my own CDP fetch probe. No FATAL, AndroidRuntime or panic lines.

## Not tested / caveats

Haptics; the squish at the Upcoming end; the >40 confirm dialog; a Month picker "Make missing" with several periods. The `adb forward` for CDP dropped twice (after `adb reverse --remove`, and once later) and was re-created.
