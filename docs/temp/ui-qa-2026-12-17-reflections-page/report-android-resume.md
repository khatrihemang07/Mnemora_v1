# Android: Backlog auto-resume after the Provider returns (2026-12-17)

Branch `feat/reflections-page` at 6565909d. Phone 10BD8H0UM50004X, Sandbox only. `CARGO_BUILD_JOBS=2 make android-sandbox` (one build, installed over existing data). No app code changed. Driven by CDP (`__TAURI_INTERNALS__.invoke`: journal_entry_create, ai_reflection_backlog_add, ai_reflections_start, ai_reflections_status), polled about every 5 s.

## Setup
- Entry on 2026-10-20 (no Day Reflection), added to the Backlog with `ai_reflection_backlog_add` (same as Make missing).
- Due work: Entry added on 2026-11-30 (has a kept Day Reflection, so it went stale; within 35 days).
- `adb reverse --remove tcp:8080`, then `ai_reflections_start` (a round) -> state "waiting Local AI Wrapper", Backlog waiting=1 (about 4 s later). Screenshot of the line: android-resume-04-run2-waiting.png (run 2).

## Run 1 (with due work, the earlier failing condition)
- Waiting from 15:57:45. Reverse restored 15:57:58, nothing touched.
- Round resumed at 15:58:45 (state "making"): about 47 s after restore, about 60 s after the wait began.
- The stale 30 Nov Day was made first (about 85 s, slow model), then the Backlog item 20 Oct started at 16:00:10 and finished 16:00:23; Backlog empty.
- Result: PASS (before the fix this stayed Waiting 4+ min).

## Run 2 (no due work)
- Waiting from about 16:00:30; restored 16:00:38. Moved to "making" at 16:01:32: about 54 s after restore, about 60 s after the wait began. Backlog drained by 16:02:02.
- Result: PASS. Screenshot android-resume-05-run2-moved.png (if present, taken at the first non-waiting poll).

Both are at the 60 s retry (BACKLOG_RETRY), well under 90 s. Polling resolution about 5 s.

## Cleanup / side effects
- The three test Entries (20 Oct, 21 Oct, 30 Nov) were deleted. Day Reflections for 20 Oct and 21 Oct (and a remade 30 Nov) remain in the Sandbox data; deleting the 30 Nov Entry made that Day stale again but it stays idle (status idle at 16:02:23).
- adb reverse and the CDP forward removed; no gradle process left. Phone not locked/changed; no settings touched.

## Caveats
- I did not tap the UI buttons ("Make missing", Try now); the same Backlog add and round-start commands were invoked over CDP. The Waiting screenshot is from run 2 only (it shows the Reflections page, "Waiting for Local AI Wrapper . 1 . Pause . View").
- I did not verify that due work was strictly attempted before the Backlog item in run 1 (state went straight to Waiting); the order of making afterwards (30 Nov then 20 Oct) is consistent with it.
