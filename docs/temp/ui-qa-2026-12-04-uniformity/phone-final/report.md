# Phone final check, feat/ui-uniformity (Sandbox debug APK), 2026-12-04

Device 10BD8H0UM50004X, only com.hemang.mnemora.sandbox touched (install -r). adb dropped intermittently; self-recovered, a few truncated screencaps were retaken.

| # | Check | Result | Shots / notes |
|---|---|---|---|
| 1 | Activity "Today" pill sits bottom-right above tab bar, no overlap with day heading or count | PASS | 21, 22. Heading "Friday, 4 December [Today] 46 changes" and "Tuesday, 27 October / 79 changes" clear. Pill only sits at the right edge of the row area; in 21 it is next to (not over) the "Asked / Answered" meta text, tight but not covering. |
| 2 | Title row y matches across pages | PASS | Title baseline y=148 (900px-wide display) in Journal (10 via 60), Todo/Inbox (64), Activity (20), Sync (30), Settings (31). Sync tabs row sits below at 262. |
| 3a | Journal New entry sheet, keyboard up: flush on keyboard, nothing hidden | PASS | 40, 41. Small ~25px gap between input border and keyboard top only. |
| 3b | Type + check gives toast | PASS | 42 "Entry added to Today / Open" |
| 3c | Journal sheet, keyboard hidden (Back once): bottom padding above gesture bar | PASS | 43. ~30px padding, sheet bottom at nav bar. |
| 3d | Todo Quick add, keyboard up | PASS | 50, 51. Chips and submit all visible, sheet flush. |
| 3e | Type + submit gives toast | PASS | 52 "Added "FinalQAtask" to Inbox" |
| 3f | Todo sheet keyboard hidden | PASS | 53. Notes chip row/submit fully visible, ~25px padding above gesture bar. |
| 4 | Sweep: Home, Journal, Todo Today, Activity, Settings (also Sync) | PASS | 00, 60, 11, 20, 31, 30. No layout breaks. |
| 5 | Cleanup via app UI | PASS | Entry deleted via row menu (62/63), task deleted via detail menu (66/67, toast "Deleted ... Undo"). |

## Notes
- Sheets opened from the Settings page (More tab) work the same as from other pages.
- Pre-existing QA data from earlier runs left untouched.
- No bugs found.
