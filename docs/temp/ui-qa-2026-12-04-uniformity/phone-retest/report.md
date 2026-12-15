# Phone re-test: feat/ui-uniformity (Sandbox debug APK), 2026-12-04

Device 10BD8H0UM50004X, dark theme, Serif font. Only `com.hemang.mnemora.sandbox` touched. adb dropped a few times (self-recovered).

| # | Check | Result | Shots / notes |
|---|---|---|---|
| 1a | New entry sheet from Home: whole sheet (chip, editor, check) above keyboard from first frame, stays so over 4 lines | PASS | 01, 02 |
| 1b | Todo page / Journal page: same | PASS | 11, 12 (Todo), 21, 22 (Journal) |
| 1c | Check saves, toast "Entry added to Today / Open" | PASS | 03 (Home) |
| 1d | Back-dismiss with text saves + toast | PASS | 24 (first Back hides keyboard, second dismisses; toast shown; entry in Journal 25, Activity 42) |
| 1e | Nothing typed into docked composer; no stray Entries | PASS | 25: composer empty, exactly 3 new entries. "Cardentry"/"a" entries are old data (Activity 25 Oct / 24 Nov) |
| 2a | Todo Today heading single line, progress drops below inside margin | PASS | 10, 80 |
| 2b | Upcoming "Saturday, 5 December [Tomorrow]" one line, "1 task" below | PASS | 30 |
| 2c | Activity pinned heading with Yesterday badge | PASS | 50 ("1 change" drops below, right-aligned in margin; floating "Today" pill overlaps it, see note) |
| 2d | Journal headings unchanged | PASS | 20 |
| 3a | Todo Views and Lists sheet items serif | PASS | 31 (section label "Lists" still sans) |
| 3b | Activity Filters option labels serif | PASS | 43 |
| 3c | Sync tabs + "Paired devices" serif | PASS | 60, 61 |
| 4 | Activity title row height matches other pages | PASS | 42 title y=148 same as Todo 10 (Sync title y=160, taller refresh button) |
| 5 | Burst ("N changes") hairlines reach same right edge | PASS | 44 |
| 6a | Conflicts rows consistent title alignment | PASS | 61 (all titles x=138) |
| 6b | Show / Use-instead button below the detail line | PASS | 61 (resolved rows; button below detail) |
| 6c | Show/Compare on an open conflict | BLOCKED | no open conflicts ("Nothing needs you") |
| 7a | Complete 3 tasks quickly gives one grouped toast | PASS | 81 "3 Tasks completed / Undo" |
| 7b | Todo + FAB quick add | PASS | 82-84 toast "Added Retest quick task to Today" |
| 7c | Activity search / Go to date / Filters | PASS | 51, 52 (search "retest"), 48, 49, 50 (jump to 3 Dec), 43 |
| 7d | Settings > Appearance Font Sans/Serif | PASS | 72 Sans live (whole page sans), 75 Discard restores Serif. Did not check other pages under Sans (unsaved bar; I discarded rather than saving) |
| 7e | No layout breaks Home, Journal, Todo, Activity, Sync, Settings | PASS | 00, 20, 10, 42, 60, 70 |

## Observations (minor)
1. Activity search view still shows the "Any date" chip (51), same as before (previous bug 7, unchanged).
2. Activity heading's "N change(s)" count sits under the floating "Today" pill while that pill is visible (50), partly overlapped.
3. Sync title row sits about 12px lower than other pages (60 vs 10).
4. New entry sheet has a thin gap strip (~30px) between the sheet and the keyboard (01); cosmetic.
5. While a Settings change is unsaved (Sans picked), bottom tab taps did not navigate (guard); presumably intended.

## Left behind (not cleaned)
Journal entries today: "Retest line one...", "Todo retest A / Second line / third", "Journal retest back / dismiss". Todo: new task "Retest quick task" (Today, open); three overdue tasks completed (qa-fix-MAC, mac-PhoneOnly, phone-PhoneOnly; my Undo tap came too late). Font is Serif (unchanged).
