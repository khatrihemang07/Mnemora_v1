# Reflections page: Android re-check (2026-12-17)

Branch `feat/reflections-page` at bc1faf97. Phone 10BD8H0UM50004X, Sandbox only. `make android-sandbox` rebuilt and installed over existing data. Mac Wrapper on :8080 via `adb reverse` (removed afterwards, as are all forwards). For the non-transient stop a throwaway Mac server on :8099 returning HTTP 401 was reverse-mapped to the phone's :8080 (killed afterwards). Screenshots `android-re-*.png`. Theme and tab bar untouched. A leftover paused-Backlog state from the previous run was found on start. The Backlog made the 5 missing Days (25-29 Nov) and Week 23-29 Nov in the Sandbox data.

| # | Item | Result | Evidence |
|---|------|--------|----------|
| 1 | Cold load of old link | PASS | Full load via CDP `Page.navigate`. History trace: replaceState chain ends at `/ai/reflections?kind=day&date=2026-12-10`, no later write; still there after 11 s, Thu 10 Dec shown (01) |
| 2 | Provider unreachable | PASS, except auto-resume | Line "Waiting for Local AI Wrapper . 5 . Pause . View", no spinner, no "stopped" (06); sheet shows every period "Waiting" (07). Pause/Resume work (DOM text). After restoring `adb reverse` it did NOT resume by itself in 150 s. "Try now" resumed it at once ("Making 1 of 5", 09). See bug 1 |
| 3 | Background during Backlog | PASS (caveat) | Home 45 s while Making 2-3 of 5, and Home 40 s during Making the Week; both continued and finished, no "stopped" (10, 16). Caveat: I cannot prove Android actually froze the webview during those 40-45 s; previous run's failure was at 25 s |
| 4 | Non-transient stop | PASS | 401 from the throwaway server: single line "Stopped after 0 of 1 . Try again . View" (13); View sheet: red "Stopped: The AI service rejected the key. Check the key and try again." at the top and the same reason on the period (14). Try again with real Provider recovered |
| 5 | Backlog line and sheet footer | PASS | Line is one row, no wrap, spinner variant same height (09b, 13); the line sits at the same row in all states. Sheet footer: Clear 16..84 and Pause 294..377 of 392 px, both 44 px tall, padded, clear of the nav bar (07, 14) |
| 6 | Header height jump | PASS | Pager row top = 108 CSS px on every Day/Week/Month tested, with and without a Reflection (10 Dec, 27 Nov, 12 Dec...). "Reflection menu" button slot is always in the DOM at 333,48 44x44 |
| 7 | Touch targets >= 44 | PARTIAL / FAIL | OK: Try now 71x44, Week of 23 Nov 123x44, Day/Week/Month 123x47, Pause 41x44, pager arrows/label/calendar 44x44, Make a Reflection 148x44, Clear/Pause in sheet 44. FAIL: Calendar picker arrows 28x28 (Previous/Next month), Month-grid year arrows 28x28, month cells 119x40, picker month/year header button 305x32, day cells 51x42, "Make N missing in..." picker button 369x28 high, backlog line "View" only 34 wide. No pseudo-element hit area |
| 8 | Pager row centred, steady arrows | PASS | Label centred at x=196.5 of 392; prev x=64, next x=284.7, choose x=333 identical for Day, Week (all four labels), Month (hdr.mjs measurements; 01, 25) |
| 9 | Kind carry | PASS | Month Dec -> Day lands 16 Dec (not 1 Dec). Day 12 Dec, 5 Dec, 2 Dec (week 30 Nov straddling) and 29 Nov each return to the same Day after Week > Month > Week > Day (URLs). Not tested: Month Nov -> Day |
| 10 | Todo date sheet | PASS (caveat) | Task "Return the Amazon parcel" date sheet opens, Today/Tomorrow/Weekend/Next week/No date, scrolling week calendar from 17 Dec, Add time, Repeat, Save (20). Cancelled with Back, date still 11 Dec. It has no arrows so the arrow change does not apply. I have no pre-change baseline to compare layout with (the selected 11 Dec row is scrolled out of view, header "Fri 11 Dec") |
| 11 | Regression | PASS | Kind bar drag changes kind (a 600 px drag crosses two segments by design; 200 px = one), no Module change; pager swipe steps Day (12>13>12>11); body swipe left -> /ai, right -> back; picker sheet opens (04, 12); Month "Reflect so far" with "not over yet" text (25); parts strips with marks (12, 25); Day "Week of ..." link |

## Remaining bugs, ranked

1. MEDIUM: Backlog does not retry by itself when the Provider returns. Waited 150 s after the tunnel came back: still "Waiting", only "Try now" moved it (it needs a retry timer or a visibility/network trigger). Likely `src/modules/ai/reflection-queue.svelte.ts` / `crates/ai/src/reflections_backlog.rs` (waiting branch has no re-arm).
2. LOW-MEDIUM: touch targets still below 44 px in the picker Sheet: month/year arrows 28x28 (Calendar day and month modes), month grid cells 40 px, header month button 32 px, "Make N missing" 28 px tall, "View" 34 px wide. Likely `src/lib/ui/Calendar.svelte` (and the picker sheet in `src/modules/ai/`).
3. LOW: the unreachable state shows two nearly identical lines ("Waiting for Local AI Wrapper . 5" and "Waiting for Local AI Wrapper . Try now"), one redundant.
4. LOW: previous run left the Backlog paused; paused persists across app restarts (the first Make after launch showed "Backlog paused . 5 waiting" until Resume). Probably intended, but surprising right after "Make N missing".
5. NOTE: Todo date sheet scrolling calendar hides the selected past date; not verified against a baseline.

## Console / logs

No JS errors, no unhandled rejections, no Rust errors found in logcat grep (no hook was installed over the many full reloads, so this is the logcat only). The known CSP "style-src" inline style noise was not re-checked.

## Not tested / BLOCKED

Real OS freezing of the webview during background (see 3), Month Nov -> Day carry, stale-flag state, >40 confirm dialog, deep link scheme (not registered in Sandbox).
