# Phone QA: feat/ui-uniformity (Sandbox debug APK), 2026-12-04

Device 10BD8H0UM50004X, 1080x2400, dark theme. Only `com.hemang.mnemora.sandbox` touched. adb dropped twice for a few seconds (recovered by itself). Font setting restored to Serif at the end. Test data added: 2 Journal entries ("Phone QA entry one", "Second phone entry"); ticked/undone tasks.

| # | Check | Result | Screenshots / notes |
|---|---|---|---|
| 1 | Fonts serif content / sans metadata: Home, Journal, Todo (Today/Upcoming/Inbox/All/Done/List), Activity, Settings, Sync | PASS (with bug 4) | 00, 01, 11, 20, 21, 23, 24, 25, 31, 40, 41, 47, 48, 49. Times, counts, chips, tab labels sans. Exceptions: bug 4. |
| 1b | Settings > Appearance > Font Sans and back, Page width exists, no layout break | PASS | 41, 42 (Sans live, whole app incl. tab bar, Home 45, Todo 43), 46 (Serif restored). Page width Narrow/Default/Wide present, hint shown. |
| 2 | Toast grouping: one toast "N Tasks completed · Undo", above tab bar | PASS | 12 ("4 Tasks completed"), 16 ("3 Tasks completed"), one line. Undo restored all 3 (17). Toast over a bottom sheet (top position): BLOCKED/not shown, the sheet toast for New entry appeared above the tab bar after the sheet closed (06). |
| 3 | Activity rows: time above text, small coloured icon, no source tags | PASS | 31, 32, 33. Device name only for other device ("Hemang's MacBook Air"). |
| 3b | Day headings large, Today/Yesterday badge + count, pinned | PASS (see bug 6) | 31, 32 (Friday pinned), 33 (Thursday pinned). Count right-aligned. |
| 3c | Header search / Go to date / Filters | PASS | 34, 35 (search field, keyboard, "Any date" chip), 36 (Go to date sheet, dots on 3 and 4), 38/39 (Filters: Module, Kinds, Device; no Source section). Tapping a day in Go to date: result shot 37 (jump not inspected in detail). |
| 4 | Todo/Activity rows + dividers match Journal; Todo tap/complete/swipe | PASS (minor bug 7) | 11, 20, 23, 24; complete OK (12); swipe left opens "When" sheet (51). Drag reorder: NOT TESTED. |
| 5a | Long-press Journal tab opens New entry sheet (date chip, editor, ✓) | PASS | 02 |
| 5b | Keyboard must not hide ✓ / editor | FAIL | 02, 03, 04: with the keyboard up the editor and ✓ are fully hidden behind it. Only visible after pressing Back to hide the keyboard (05). Todo quick-add sheet handles the keyboard correctly (26, 28). |
| 5c | ✓ saves, toast "Entry added to Today · Open", Open goes to Journal | PASS | 06, 07 |
| 5d | Back dismiss saves + toast; empty dismiss adds nothing | PASS | 08 (saved + toast, 2 entries in Activity 31), 09/10 (nothing added, no toast) |
| 6 | Todo quick add: FAB and long-press Todo tab | PASS | 26 (sheet "Quick add to Inbox", chips, keyboard OK), 28; inline "New task" row also works (13b) |
| 7 | Top bar hides New entry / New task on phone | PASS | Home 00, Journal 01, Todo 11, Activity 31, Sync 47: no such buttons |
| 8 | Upcoming "Tomorrow" badge; Todo Today shows day heading | PASS (see bug 3) | 20, 11 |
| 9 | Alignment / clipping | see bugs | |
| - | Sync Log heading pinned with count; Conflicts group labels | PASS | 48, 50, 49 ("Resolved automatically" uppercase divider) |
| - | Activity "N new" pill | BLOCKED | needs an incoming change from another device |

## Bugs

1. (High) New entry sheet is hidden by the keyboard. Steps: Journal tab long-press; sheet opens and the editor takes focus, keyboard opens. Expected: sheet lifts above the keyboard, editor and ✓ visible (as the Todo quick-add sheet does, 26). Actual: only the "New entry" title shows above the keyboard; user types blind and cannot reach ✓ (02, 03, 04). Back hides the keyboard and reveals the sheet (05).
2. (Low) Stray text under an empty heading in the Journal while the sheet is open: "Cardentry" appeared under "Sunday, 25 October" (05, 06) and vanished after Open (07). Looks like part of the typed text ("Phone QA ...") leaked into a Journal editor/draft behind the sheet. Needs a check in the app (maybe an adb input artefact).
3. (Medium) Todo Today day heading wraps: "Friday, 4 / December", and "10 of 15 done" overflows past the right page margin (about 22px past the divider edge) (11, 12). Same two-line heading on Upcoming ("Saturday, 5 / December" + Tomorrow + "1 task", 20) and pinned Activity headings with a Yesterday badge ("Thursday, 3 / December", 33). Wanted: single line (shrink or drop the progress bar), count inside the margin.
4. (Low) Font inconsistencies in Serif mode: Todo "Views and Lists" sheet (All, Done, Dqlist, New list) is sans while the More sheet is serif (22 vs 30); Activity Filters sheet labels (Written, Edited...) are sans (38, 39); Sync tabs and "Paired devices" label are sans (47). Decide per F3 (dialogs/sheets are content).
5. (Low) Activity header row is about 14px lower than other pages' title row (title y 162 vs 148 in 31 vs 11) because of the three icon buttons.
6. (Low) Activity burst rows (grouped "N changes" with chevron) have a hairline that stops short (about 46px before the right edge) versus normal rows (32).
7. (Low) Activity search view still shows an "Any date" range chip (35); spec says "Any date" is removed (same as desktop bug 6).
8. (Low) Sync Conflicts/Resolved rows: large vertical gap between title and the "Show" / "Use ... instead" button, and some rows have a leading dot, others not (49).
9. Observation: Back from Todo went to Journal (history-based), fine. Journal after the sheet closes is scrolled to the top, not Today (10).
