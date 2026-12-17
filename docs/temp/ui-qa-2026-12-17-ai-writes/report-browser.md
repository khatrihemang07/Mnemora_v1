# UI QA: feat/ai-writes (browser, mock IPC)

Setup: Vite on 47821 (this worktree only, killed after), ego-browser, Apple built-in display (screen 1280 wide). Dark Reader was active; neutralised per page with `<meta name="darkreader-lock">` (colours judged with it off). Desktop 1268 px; phone = CDP 380x800 mobile + touch emulation (per round). Dark and Light checked on desktop; phone checked in dark only. AI Module enabled in Settings, Provider + Model added by hand (mock starts with none).

Mock limits that shaped the test:
- The mock never produces a Run with `changes` (`mock-ai.ts:964` always `changes: []`). The Changes card was tested by emitting a real `toolEnded` event with `changes` through the app's own event bus during a slow Run.
- `__activityMock.add` cannot make a "by AI" or "from Next" row, and `clashes` is always `[]`. By AI marks, from Next marks, clash toast and "Use ... instead" could not be reached.
- Applying a Proposal / Reply does not add Activity rows or (except Reschedule, Reply) change Todo/Journal. Mock module toggles and `ai.*` settings are not kept over a full reload (Modules must be re-enabled each load).

| # | Item | Result | Evidence |
|---|------|--------|----------|
| 1a | Reflections Day: Proposal button under items, kind menus | PARTIAL | 04, 06. Button present, labels right. Not accent coloured (bug 2). Intention: Make it a Task, Already done, Reply, Ask AI; Slipping/Due: Done, Reschedule, Won't do, Reply, Ask AI; others Reply, Ask AI |
| 1b | ⋯ hover/focus desktop, always on phone | PASS | 05 (hover), 14 (focus ring + shown on focus), 33 (phone). 44x44 on phone |
| 1c | Apply each Proposal kind: toast with Undo, faint row, "✓ ... · Open · Undo", Undo restores | PASS | 07, 08-*. Made a Task, Rescheduled to Sat, Marked done, Added a step, Replied/Write about; Undo restored the Proposal |
| 1d | Make it a Task opens real Quick add pre-filled | PASS | 11. Quick add with the line, Saturday chip parsed from "weekend" (Proposal said "tomorrow") |
| 1e | Reschedule opens When picker, "Rescheduled to <day>" | PASS | 12. Picker anchors at top-right and covers the heading area; fine |
| 1f | Already done / Won't do handled lines | PASS | 13. "✓ Already done · Undo" has no Open (correct, writes nothing) |
| 1g | Reply: Enter saves (desktop), Esc cancels, Save button (phone), toast "Saved to today · Open" | PASS | 09, 35. Enter on phone inserts a newline, Save saves |
| 1h | Reply Entry starts with a quote line linking back | FAIL | 10. Quote line renders as raw `[text](mnemora://ai?reflection=...)` (bug 1) |
| 1i | Reply on phone docked above keyboard | PARTIAL | 34. Box is inline under the row, not docked; not auto-focused on phone (keyboard not testable here) |
| 1j | Ask AI: new Conversation sent at once, "From Next · <date>" chip | PASS | 15. Needs a Model chosen first (otherwise "Choose a Model first", see note A) |
| 1k | Home Next card, same actions | PASS | 16, 17, 45. Handled state shared with Reflections |
| 1l | Week / Month / past Day / So far | PARTIAL | 18-20. Day, past Week (14-20, 7-13), So far show Proposals and ⋯. Month not opened on a kept Reflection; So far byline "by AI, suggested in So far" not reachable (no Activity rows from mock) |
| 1m | Keys R, ←/→, D/W/M, '.', '/' work, none fire while typing in Reply | PASS | Typed "dwmr./ ok" in Reply: tab, date, view unchanged. Keys outside Reply switched views |
| 1n | Dismiss x / swipe still work | PARTIAL | × present (Home, 44 px phone), absent on past Reflections as designed. Click/swipe not exercised |
| 2 | Changes card: "Changed N things · Undo all", row Undo, "Undone · Redo" | PARTIAL | 40-44. Works on a live Run (injected). Row Undo hover-only on desktop, toast "Undid 2 changes · Redo". Reload persistence not testable (mock stores no changes; undone state did read back from the log for the same records on a second Run). Gap: mock cannot make a Run with changes |
| 3a | Activity: Undo on row hover/focus; History sheet on phone | PASS | 22, 37, 38. Undo per change in History, 44 px |
| 3b | Toast "Undid “...” · Redo" | PARTIAL | 23. Quotes the row detail ("Created in Errands"), not the item title (note B) |
| 3c | Clash toast, "Use ... instead" kept after reload, by AI / from Next marks | NOT TESTED | Mock cannot produce them |
| 3d | Filters > Made by > AI changes, badge, Clear | PASS | 25, 26. Badge "1", Clear(1) resets; result empty since no AI rows |
| 4 | AI Settings "Changes" switch between Providers and Reflections, help line, persists | PASS | 27. Persists across navigation (auto-saves). Stale line under Providers (bug 5) |
| 5a | 44 px touch targets on phone | FAIL | Handled-line Open/Undo 31x16; Changes "Undo all" 67x28 (bugs 3, 4). Everything else new measured 44 |
| 5b | No overflow at 380 | PASS | scrollWidth 380 on Home, Reflections, AI, Activity |
| 5c | Focus rings, aria labels | PASS | 14. Labels: "Actions: <line>", "Dismiss: <line>", "Let the AI change Journal and Tasks" |
| 5d | Console | PARTIAL | No errors. 571 `[TAURI] Couldn't find callback id` warnings from the mock's event listeners (likely pre-existing, not compared with main) |
| 5e | Light theme | PASS | 50-52 |

## Bugs, ranked

1. Reply quote link is not a link (Journal). The Reply Entry begins `> [What would make the mornings easier? — Next, Wed 16 Dec](mnemora://ai?reflection=...)` and shows as raw text. Repro: Reflections > Day > ⋯ (or Proposal "Write about") on "To think about" > type > Enter > open Journal, Today (screenshot 10). Cause: `SAFE_HREF = /^(https?:|mailto:|tel:)/i` in `src/lib/ui/markdown/ast.ts:30` and `editor-core.ts:90` rejects `mnemora:` links (ordinary `https` links render). Allow `mnemora:` (and route it via `src/shell/deep-links.ts`).
2. Proposal button is not accent coloured. `NextRow.svelte:241` passes `text-(--hue-ai)` but Button's secondary variant already has `text-ink` and wins (computed colour is ink, not the `--hue-ai` purple). Fix with a variant/override that wins (e.g. `!text-(--hue-ai)` or an accent variant).
3. Handled line Open / Undo are 31x16 on phone (spec: 44 px). Repro: phone width, apply any Proposal, measure the "✓ ... · Open · Undo" links; elementFromPoint 10 px away hits other elements. Also the one-line row text button is 22 px high. File: handled line in `src/modules/ai/NextRow.svelte` (around the `Open` / `Undo` buttons).
4. Changes card "Undo all" is 67x28 on phone. `src/modules/ai/ChangesCard.svelte` (row Undo is 44 px).
5. Stale help text under Providers in AI Settings: "Answers use your Journal and Tasks, read only, ..." contradicts the new Changes switch and sits inside the card's bottom border. Settings AI card (Providers footnote).
6. Low. Undo toast names the row detail, not the item: `Undid “Created in 🛒 Errands”` (`src/lib/activity/undo.ts:72`, `what` = row phrase). Spec reads `Undid “…”`; consider the item title.
7. Low (mock). Undoing a "Done" in Activity shows a new row labelled "Done · for Thu 3 Dec ..." with its own Undo; an Undo row is not told apart from a normal Done in the list (screenshot 38).

Notes: A) Ask AI from Next with no Model chosen only toasts "Choose a Model first" after navigating to a blank new Conversation; the Model pick is not remembered by the mock until a question was sent. B) Mock gaps listed at top should be filled (Run with changes, AI/Next rows, clash) so these paths can be QA'd.

Screenshots: this folder, `NN-*.png`.
