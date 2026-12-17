# UI QA round 3: feat/ai-writes @ 545dec58 (browser, mock IPC)

Setup: Vite from this worktree on 127.0.0.1:47831 (killed at the end), ego-browser, Apple built-in display only. Desktop 1280 px; phone = CDP 380x800 mobile + touch (emulation lasts one script round, so each phone flow ran in one round after a fresh load). Dark Reader neutralised per page with `darkreader-lock`. Dark and light checked on desktop and phone. No adb, no cargo, no System Settings.

Mock facts: a full reload resets the mock (theme, Providers, Todo); only Module toggles and some settings persist. AI Module had to be switched on and a Provider + Model added per session. Mock Runs make one change each, so a multi-change Changes card could not be built. The mock returns the same Reflection for every day and week.

Screenshots: `r3-NN-*.png` in this folder (some numbers are overwritten retakes; `r3-79-state.png` is a stray state shot).

## A. Round-2 bugs

| # | Item | Result | Screenshot |
|---|------|--------|-----------|
| A1 | R2 new bug 1: clash toast text cut off. Now wraps to 2 lines, "Use mine instead" beside it | PASS | 41, 80 |
| A2 | R2 new bug 2: "by AI" link reloads the page. `window.__marker` survives, URL becomes `/ai/reflections?kind=day&date=2026-12-16`, no reload | PASS | 44 |
| A3 | R2 new bug 3 touch targets, phone: "by AI" 44x44, handled-line Open and Undo 44x44 (hit-test 97%), toast buttons 44 high, row "Use mine instead" 100x44 | PASS | 71, 72, 80 |
| A3b | Phone long-press menu item "Undo Done" is 182x36 (under 44) | FAIL | 78 |
| A4 | R2 new bug 4: AI Settings footnote padding (p has 12 px bottom padding, card border 1 px below) | PASS | 48 |
| A5 | R2 new bug 5: Reply textarea looks unstyled. Still `padding 0`, `border-radius 0`, 22 px high, square ring, desktop and phone | FAIL | 17, 74 |
| A6 | R2 new bug 6: So far origin shows raw ISO date. Day now reads "So far · Wed 16 Dec · 14:05". Month reads "So far · December · 20:40" (fine) | PASS | 36, 35 |
| A7 | R2 new bug 7: Dismiss tooltip reads the whole line | NOT TESTED (hover tooltip not re-checked) | |
| A8 | Round-1 bug 3 and 5 (handled-line size, Undo wording naming the item): `Undid "Water ferns"`, `Undid "buy milk"` | PASS | 38, 83 |

## B. Next (Home and Reflections page)

| # | Item | Result | Screenshot |
|---|------|--------|-----------|
| B1 | Home: Mark done, toast Undo, handled-line Undo, apply again after Undo (desktop) | PASS | 02, 03, 04 |
| B2 | Home: Move to Sat, New Task, Add a step: apply, toast Undo, apply again | PASS | 05, 07, 08 |
| B3 | Fixed actions: Done, Reschedule (picker, "Weekend Sat"), Won't do, Already done, Make it a Task (opens Quick add pre-filled, parsed "Saturday", then Enter) each give handled line + toast, Undo, act again | PASS | 10 to 14b, 16 |
| B4 | Reply: desktop Enter saves ("Saved to today · Open"), handled line Replied (Open, Undo), handled-line Undo removes the Journal entry, Reply again works; phone Sheet with Save button works | PASS | 15, 18, 28, 74, 75 |
| B5 | Reply toast has only "Open", no Undo (the Undo lives on the handled line) | PARTIAL, differs from every other action | 18 |
| B6 | Ask AI starts a new Conversation with "Tell me more about this and what I could do: ...", From Next chip; handled line "Asked" (Open goes to the Conversation); act again opens a new one | PASS | 23 |
| B6b | Ask AI with no Model chosen (fresh Provider, no earlier Conversation): lands on empty /ai with toast "Choose a Model first." and the question is lost | PARTIAL | 23 (first try) |
| B7 | Handled line identical on Home, Day, Week, Month So far and a past Day (15 Dec) | PASS | 24, 29 to 33, 57 |
| B8 | Reflections: Write about Proposal (To think about) opens inline compose, saves an Entry, handled line Replied | PASS | 26, 27, 28 |
| B9 | Week and Month "Reflect so far": Mark done and Move to Sat, toast Undo, again | PASS | 30, 31, 32 |
| B10 | Undo via toast or handled line gives no "Reopened"/"Undid" confirmation (item just reappears) | PARTIAL (consistent, maybe intended) | 06 |
| B11 | Dismiss: click on desktop, swipe on phone with toast Undo that restores the item | PASS (phone) | 84 |
| B12 | Phone Home and Reflections Next: toasts above the bottom bar, handled line fits, no overflow | PASS | 71, 85, 86, 87 |

## C. Activity

| # | Item | Result | Screenshot |
|---|------|--------|-----------|
| C1 | Right-click row opens "Undo Done" menu (desktop) | PASS | 37 |
| C2 | Long-press row opens the same menu (phone touch) | PASS | 78 |
| C3 | Undo toast names the item, Redo works (list gets "Reopened" row) | PASS | 38, 39, 79 |
| C4 | Second Undo of the same change refused: "That change is already undone. Undo the Undo to bring it back." (desktop). The original row still offers "Undo Done" | PASS (desktop), PARTIAL (row still offers it) | 40 |
| C5 | Double Undo on phone | NOT TESTED reliably (long-press on the grouped row did not reopen the menu in two attempts) | 81 (stale) |
| C6 | Clash: toast "Undid · your later Due date Fri 20 Dec replaced" + one "Use mine instead"; the Undo row has the same button; both give "Kept your later change to ..." + Undo | PASS | 41, 42, 43, 80 |
| C7 | "by AI" moves in-app (see A2); So far mark is plain text | PASS | 44 |
| C8 | Filters: AI chip and "Made by AI changes" filter 3 rows, "Clear" works; filter persists across a reload | PASS | 45, 46, 47, 61 |
| C9 | Activity list did not refresh when the mock added rows (`__activityMock.empty()/add()`) until I navigated away and back | PARTIAL, probably mock-only | 35 |

## D. Changes card

| # | Item | Result | Screenshot |
|---|------|--------|-----------|
| D1 | Run "add ..." gives Changed 1 thing with Undo all and a row Undo | PASS | 49 |
| D2 | Row Undo, Undone strike + Redo, toast Undid "...", Redo | PASS | 50 |
| D3 | Undo all, Redo (single change only) | PARTIAL (mock Run makes one change) | 51 |
| D4 | Phone: Undo all 71x44, Undo 61x44, Redo 53x44 | PASS | 82, 83 |

## E. Regression

| # | Item | Result | Screenshot |
|---|------|--------|-----------|
| E1 | Todo, Quick add (Q) with toast, Journal N, light and dark | PASS | 52 to 55 |
| E2 | Reflections keys (W, M, D, arrows, ".") and the date picker | PASS | 56 |
| E3 | Toasts elsewhere wrap to two lines cleanly (error toast, Quick add toast) | PASS | 40, 54, 91 |
| E4 | Phone Quick add: toast overlaps the sheet's lower edge; chip row is clipped by the send button ("P...") | PARTIAL, looks pre-existing | 90, 91 |
| E5 | No console errors or unhandled rejections (hooked) on desktop and phone | PASS | |
| E6 | No horizontal overflow at 380 (scrollWidth 380 on Home, AI, Activity, Reflections, Journal, Todo) | PASS | |
| E7 | Light theme on desktop and phone (Home, Activity, toast) | PASS | 59 to 61, 87 |
| E8 | Phone Reflections Week/Month/So far, phone Changes after Reply, Ask AI on phone | NOT TESTED | |

## Bugs, ranked

1. Low-medium. Reply box (desktop and phone Sheet) is still unstyled: `padding 0`, `border-radius 0`, 22 px high, square ring hugging the text, next to rounded inputs elsewhere (r3-17, r3-74). Repro: Next row actions, Reply. File: `src/modules/ai/NextCompose.svelte`.
2. Low-medium. Ask AI with no Model chosen sends the user to a blank /ai with "Choose a Model first." and the question is dropped, no prefill (`src/modules/ai/AiPage.svelte` line ~194: `else if (asked) notifyError(...)`). Repro: fresh install-like state, a Provider but no earlier Conversation, Ask AI on a Next item. Should prefill the composer with the question. Might be mock-sensitive (the mock has no default Model), but the code path is real.
3. Low. Phone long-press menu item "Undo Done" is 36 px high (should be 44). Repro: Activity on a phone, long-press a row (r3-78). File: the Activity row menu in `src/lib/activity/ActivityRow.svelte` (or its menu component in `src/lib/ui`).
4. Low. Reply toast offers "Open" but no Undo, unlike every other Next action; Undo exists only on the handled line. `src/modules/ai/NextCompose.svelte` / the reply toast call.
5. Low. After a successful Undo the row keeps offering "Undo Done" (a second click gives a clear refusal toast, good). Hide or relabel it as Redo. `src/lib/activity/undo.ts`.
6. Low. Clash toast message reads "Undid · your later Due date Fri 20 Dec replaced" (leading bare "Undid ·", the item is not named, unlike other Undo toasts). `src/lib/activity/undo.ts`.
7. Low. "Write about" Reply on Reflections stores the Entry as "What would make the mornings easier?Warm socks ..." (no space or line break between quote text and reply in the Entry list) (r3-28). Possibly mock-only.
8. Low. Handled "Rescheduled" toast does not say the day (the handled line does: "Rescheduled to Sat").
9. Low. A multi-change grouped Activity row (e.g. a Next "Marked done" done twice) shows no "by AI" mark though the AI filter lists it (r3-61). Probably mock grouping.
10. Mock-only: reload resets state, mock list not live-updating on `__activityMock.add`, mock Reflection identical for every date, Run titles echo the whole prompt, a clash armed on a "Created" row mentions a Due date.

Not testable here: real keyboard docking, real touch feel, a true app reload, multi-change Changes card, double Undo on a phone.
