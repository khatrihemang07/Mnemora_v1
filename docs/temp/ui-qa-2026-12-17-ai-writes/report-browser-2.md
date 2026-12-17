# UI QA round 2: feat/ai-writes @ 87f0b9dd (browser, mock IPC)

Setup: Vite on 47821 (this worktree only, killed at the end), ego-browser, Apple built-in display only. Desktop 1268 px; phone = CDP 380x800 mobile + touch (emulation lasts one script round, so each phone flow was run in one round after a fresh load). Dark Reader neutralised per load with `darkreader-lock` (needed again after every reload; colours judged with it off). Light theme checked on desktop and phone.

Mock facts that shaped the test:
- A full reload resets the mock (Todo, Conversations, Providers, theme). Only Module toggles and `ai.*` settings persist. So "after a full reload" could only be tested as a list refetch (navigate away and back). After a reload, a deep link such as `/ai?conversation=...` redirects to `/` (the Module list is not ready when the route guard runs; likely mock/boot only).
- Applying a Proposal in the mock names the created Activity row after the toast ("Marked done"), not the real Task.

| # | Item | Result | Evidence (r2-NN-*.png) |
|---|------|--------|----------|
| A1 | Bug 1 Reply quote link renders and opens the Reflection in app (no reload) | PASS | 19, 20 |
| A2 | Bug 2 Proposal button accent (computed colour equals `--hue-ai`) | PASS | 12, 53 |
| A3 | Bug 3 handled-line Open / Undo at 44 px on phone | PARTIAL | 33. Box is 39x44 (width short of 44); the top ~8 px is overlaid by the row text button, effective hit 40x36 |
| A4 | Bug 4 Changes "Undo all" 44 px on phone | PASS | 38 (71x44; row Undo 61x44; Redo 42x44) |
| A5 | Bug 5 AI Settings line wording | PARTIAL | 21. Wording now reads "...only when you ask and the Changes switch below is on." but the line still sits inside the card's bottom border with no bottom padding (touches the edge) |
| A6 | Bug 6 undo toast names the item | PASS | 70, 01, 39 (`Undid "Water ferns"`, `Undid "to buy milk tomorrow"`). Undo all on a single-change card says "Undid 1 change" (acceptable) |
| A7 | Bug 7 Undo of Done reads "Reopened" | PASS | 09, 41, 42 |
| B1 | Changes card from real mock Run | PASS | 00 (Run), 38, 50 |
| B2 | Row Undo, Undone strike + Redo, toast Redo | PASS | 01, 39, 51 |
| B3 | Undo all, Redo, Undo all again | PASS | 04 |
| B4 | Undone state kept after navigating away and back | PASS | 05 |
| B5 | Clash toast "... replaced" with "Use ... instead", row keeps it after list refetch | PARTIAL | 09, 10, 11, 42. Works, but the toast message is ellipsised: "Undid · your later Due dat..." (bug 1 below). Not testable across a true reload (mock resets) |
| B6 | "by AI" mark links to Conversation / Reflection | FAIL | 07, 08. Hrefs are right (`/ai?conversation=conv-9`, `/ai/reflections?kind=day&date=...`) but a click does a full page reload (bug 2 below) |
| B7 | So far origin is plain text with time; "from Next" mark | PASS | 08 ("by AI · So far Day 2026-12-16 · 14:05" as a span; "from Next" as text). ISO date in "So far Day 2026-12-16" is raw (bug 6) |
| B8 | Dismiss click (desktop) | PASS | 29, 30 (toast "Dismissed from Next" + Undo) |
| B9 | Dismiss swipe (phone) | PASS | 43, 44 (row slides away, toast with Undo) |
| B10 | Week / Month / So far Next sections with actions | PASS | 22, 23, 24, 26, 27. Handled state shared across Day / Week / Month / Home. Leaving a Month "Reflect so far" run mid-generation abandons it (Making Day 6 of 11 then lost); low |
| B11 | Reply on phone is a bottom Sheet, focused | PASS | 35, 56 |
| B12 | Reply Sheet docking with a smaller viewport (keyboard stand-in) | PASS | 36 (sheet follows the visual viewport, textarea stays visible). Real keyboard not testable |
| B13 | Reply desktop Enter saves, toast "Saved to today" | PASS | 18, 19 |
| B14 | Activity phone: History sheet, Undo 44 px, clash row | PARTIAL | 41, 42. Sheet Undo and "Use ... instead" are 44 px; the inline "Use ... instead" on the list row is 146x24 and "by AI" is 29x16 (bug 3) |
| C1 | Todo: Quick add Q, task sheet, View bar | PASS | 60 to 63 |
| C2 | Journal: N new entry, edit, Done | PASS | 64 to 66 |
| C3 | Reflections keys (arrows, D/W/M, '.', '/') and date picker | PASS | 67 |
| C4 | AI page composer, Saved questions menu | PASS | 68 |
| C5 | Activity filters incl. "Made by" | PASS | 69 |
| C6 | Console errors / unhandled rejections (hooked error, console.error, rejection) | PASS | none captured on desktop sweep |
| C7 | Light theme desktop and phone | PASS | 51, 52, 54, 56, 57 |
| C8 | No horizontal overflow at 380 | PASS | scrollWidth 380 on Home, AI, Activity |

## Bugs, ranked

1. Medium. Clash toast text is cut off. The toast shows "Undid · your later Due dat..." with the "Use Fri 20 Dec instead" button beside it, so the "replaced" half of the message cannot be read (desktop 354 px, phone). Repro: `__activityMock.armClash()`, then Undo a Done row in Activity (screenshots 09, 42). Likely the toast component's text is `truncate` next to an action button, `src/lib/ui` Toast (or the toast call in `src/lib/activity/undo.ts`). Let the message wrap or shorten it.
2. Medium. The "by AI" link does a full page reload instead of an in-app navigation. Repro: Activity > click "by AI" on any AI row; a `window.__marker` set before the click is gone and the URL ends on `/` (Tauri webview would reload and lose state). Sidebar links do not reload. Cause: `src/lib/activity/RowMarks.svelte` is a plain `<a href>` with `onclick` / `onkeydown` `stopPropagation`, so the router never intercepts it. Call `router.navigate` (or let the event bubble) for in-app links.
3. Low-medium. Touch targets on phone: "by AI" 29x16, inline "Use ... instead" on the Activity row 146x24, handled-line Open/Undo 39 wide (effective 40x36 because the row text button overlaps the top ~8 px), toast Undo 47x24 (shared toast; also the clash toast action is 44 high only in the toast but 24 in the row). Files: `src/lib/activity/RowMarks.svelte`, the row's "Use ... instead" button in `src/lib/activity/ActivityRow.svelte` / `UndoControls.svelte`, handled line in `src/modules/ai/NextRow.svelte`.
4. Low. AI Settings: the Providers footnote sits inside the card border with no bottom padding (screenshot 21). File: `src/modules/ai/ProviderSettings.svelte`.
5. Low. Reply box (desktop and phone Sheet): the textarea has a square, tight focus ring with no inner padding, looks unstyled next to other inputs (screenshots 18, 35, 54). File: `src/modules/ai/NextCompose.svelte`.
6. Low. So far origin shows the raw ISO date: "So far Day 2026-12-16 · 14:05". Use the app's date format ("Wed 16 Dec"). File: `src/lib/activity/undo.ts` (`sourceMark`).
7. Low. Dismiss tooltip reads the whole line ("Dismiss: The cold mornings keep coming up. Is the radiator fixed?"); fine for screen readers, long as a tooltip (screenshot 30). `NextRow.svelte`.
8. Mock only. Reload resets the mock, and a reload deep link to `/ai?conversation=...` lands on Home. Proposal applies name the Activity row "Marked done" instead of the Task. Mock Run titles come out as "to buy milk tomorrow" (the date word is not parsed out).

Not testable here: real keyboard docking on a phone, real touch feel, Redo of a clash toast across a true reload.

Screenshots: this folder, `r2-NN-*.png` (some numbers are overwritten retakes; 00 to 70 range).
