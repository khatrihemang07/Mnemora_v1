# Autocorrect re-QA after useSpellcheck refactor, 2026-12-07
Browser mock (`pnpm dev --port 47821`, stopped afterwards) in the Brave "Agent Browser" profile. Window reported dpr 2, 1366x768 screen, i.e. the built-in Color LCD, not the BenQ (1920 dpr 1). DOM attributes read with eval. Settings changes done in-page (mock state is in-memory); no source edits.

| # | Check | ON | OFF | Result |
|---|---|---|---|---|
| 1 | Journal composer .cm-content | sc=true ac=on ws=true | sc=false ac=on ws=true | PASS (live) |
| 1 | Journal entry editor (existing entry) .cm-content | sc=true ac=on ws=true | not live-tested | PASS on, live NOT TESTED |
| 2 | Journal search | true / on | false / on | PASS |
| 3 | Todo New task title | true / on | false / on | PASS |
| 4 | Task sheet title (click-to-edit input) | true / on | false / on | PASS |
| 5 | Task sheet notes .cm-content | true / on / ws=true | false / on / ws=true | PASS |
| 6 | Todo search | true / on | false / on | PASS |
| 7 | Activity search | true / on | false / on | PASS |
| 8 | Emoji picker search (List "Change emoji") | true / on | false / on | PASS |
| 9 | Sync compare, Edit merged text editor (via `/sync?sync=on`, `__pixel.scenario('conflict')`) | true / on | false / on (ws=true) | PASS |
| 10 | Quick add (Q, on Settings) and command palette | - | quick add false/on; palette false/off (own setting, unchanged) | PASS |
| 11 | Toggle back ON restores every surface; left ON | all true, autocorrect on | - | PASS |
| 12 | Live update with editor mounted | - | Journal composer (New entry sheet opened with N on Settings > General, switch toggled underneath): false then true again, no remount | PASS for the Journal sheet |
| 13 | Live update on task sheet notes/title, entry editor, emoji picker, Todo/Activity search, Sync compare | - | - | NOT TESTED live: those surfaces live on Todo/Journal/Sync routes, Settings is a separate route, so they remount. Verified instead by toggling then navigating (all OFF, then all ON). |
| 14 | Visual: Settings > General, emoji picker, Todo, task sheet, Journal | - | - | PASS, no regressions seen (see screenshots) |

Notes: autocorrect stays "on" in every OFF state; search inputs keep autocapitalize=off; task-sheet comment textarea has no spellcheck/autocorrect attributes (not in scope). Left in mock only: a "QA list" List and a conflict scenario (reload clears).

Screenshots: r2-01-newtask, r2-02-tasksheet, r2-03/04-entrysheet-over-settings, r2-05-quickadd-off, r2-06-emoji-picker-off, r2-07-settings-general-on, r2-08-entrysheet-restored, r2-09-emoji-picker-on, r2-10-tasksheet-on, r2-11-journal, r2-12/13/14-compare, r2-15-settings-general-final-on (.png).

Bugs: none found.
