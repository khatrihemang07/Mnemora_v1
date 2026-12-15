# AI QA: the `activity` Tool (branch feat/activity, 57a48a5), 2026-12-04

## Method
- Harness: `ai_qa` (`--features seed`), variant `after`, 12 fresh Conversations (6 questions x 2). Raw report: `run1/qa-after.md`.
- Data: a scratch seed (`seed_sandbox --base <scratch> --zone Asia/Kolkata`) written as of Fri 2026-12-04 09:09; the real Sandbox DB and Production were not touched (only a read-only copy of the real Sandbox `ai_providers`/`ai_model_usage` rows for "Local AI Wrapper" and `codex-luna` was inserted into the scratch DB; no keys). The harness has no fixed-calendar flag, so the calendar is "today" (the fixture is dated from today). Earlier runs used Wed 2026-10-28; this one is Fri 2026-12-04. Saturday 24 October became Saturday 28 November (day -6, which has data; the earlier empty day Saturday 24 Oct now maps to Mon 30 Nov, not asked).
- Provider: Local AI Wrapper (127.0.0.1:8080, was up), model codex-luna.
- Expected facts built from `src-tauri/src/fixtures/recent_changes.json`, and the `activity` result sizes confirm them (20 rows for Mon 23 to Sun 29 Nov).

## Tool-call compliance
| # | Question | Tool calls | Steps | s | Paging |
|---|---|---|---|---|---|
|1|last week|activity 23-29 Nov, 6313 B, 20 rows|3|79|1 batch, complete|
|2|last week|same|2|38|complete|
|3|last week + journal|same|3|78|complete|
|4|last week + journal|NONE|1|14|"I couldn't access the tools"|
|5|complete vs create yesterday|NONE|1|11|same false claim|
|6|complete vs create yesterday|activity 12-03, 6753 B, 24 rows|2|28|complete|
|7|Sat 28 Nov|activity 11-28, 3 rows|2|24|complete|
|8|Sat 28 Nov|same|2|25|complete|
|9|passport|todo_search, journal_search, todo_read(comments)|3|30|n/a|
|10|passport|NONE|1|12|"couldn't retrieve Mnemora data"|
|11|comments this week|activity 11-30..12-04, 11653 B, 42 rows|2|31|1 batch, complete|
|12|comments this week|activity kinds=commented, 2814 B, 9 rows|2|28|complete|

Every batch of every `activity` call was complete in one page (never more than 42 rows, limit 100), so next_offset following was not exercised. When the Model called at all, it called `activity` first for the whole range (5 of 5 period questions; the passport question used the old search Tools plus todo_read, which is arguably right). **3 of 12 runs (25%) made no Tool call and falsely said it had no access** (runs 4, 5, 10). The 28 Oct repeats had 0 of 11 such runs on the same questions (earlier larger batches had ~5 of 34); so this is the zero-call flakiness of the Model, not new, but it is the main remaining failure.

## Fact grading
### Q1/Q2/Q3 "last week" (the Model chose last calendar week Mon 23 to Sun 29 Nov)
Checklist (20 facts, = the 20 rows): Mon wont_do "Check the car insurance renewal" + Entry; Tue Entry, created "Send the invoice to Harlow & Co", Comment on "Renew passport" ("Photos first, then the form."); Wed created "Plan the Lisbon trip", created "Draft the Q4 report"; Thu Entry, created "Order new running shoes", priority P4->P1 on Q4 report; Fri Entry, completed running shoes, Comment on tap washer, Comment on spare room; Sat Entry, created "Learn the violin", created "Send Mum a birthday card"; Sun Entry, created "Book the dentist", completed (occurrence of) "Take the bins out".

| Run | Present | Missing | Wrong/invented |
|---|---|---|---|
|1|18/20|completed running shoes (Fri); violin creation (only "abandoned")|priority raise placed on Wed (was Thu); "abandoned violin" put on Sat (it was set Won't do on Thu 3 Dec, outside the range; it leaked from the row's current state); shoes created put on Thu OK|
|2|18/20|running shoes created (Thu); violin creation|"abandoned violin" on Sat, same leak|
|3|18/20|running shoes created (Thu); passport Comment (Tue)|"abandoned" count includes violin (leak)|
Before (28 Oct): the old Tools could not give these; the original complaint was that transitions and Comments were missed. Now Comments, completions, priority changes and Won't do all appear. No invented facts besides the leak above.
- Moves and reschedules, the actual headline transitions (draft_priya moved to Work, council tax rescheduled, hartley rescheduled, plants skipped, violin Won't do, candles deleted), are all in 30 Nov to 4 Dec, which "the last week" excluded. The Model read "last week" as the previous Mon-Sun calendar week; most users mean the trailing 7 days (27 Nov to 4 Dec). Result: it missed everything of the last 4 days (plants, bank, dry cleaning, Anika, Hartley, prescription, Priya move, council tax reschedule, 9 Comments). The Model never said the answer ignored this week.
- Relating Journal to Tasks (Q3 only, 1 of 2 answered): the answer summarised each Entry's content correctly (Mr. Crew/Mr. Edward on Mon/Tue, seaside Fri, Downing Sat, accounts/Sheply Sun) and ended "mostly parallel, with no explicit same-day link". Honest for this seed (no real content link exists) but it is a day-by-day list with no relating, and same-day pairs (e.g. Fri: Entry and the completed shoes) are only side by side.

### Q4 (yesterday, Thu 3 Dec): 1 of 2 answered
Expected: completed plants, call the bank, dry cleaning (3); created-only Hartley reply, prescription, Anika (3); plus other transitions that day (Priya moved, council tax rescheduled, violin Won't do, candles deleted, Comments). Run 6: completed 3/3, created-only 2/3 (missed "Reply to Anika about Sunday lunch", created 3 Dec and completed 00:10 on 4 Dec). Nothing invented, but it answered only the asked split. Before (28 Oct, `todo_changes`): 5/5 runs had all 3 and 3 (6/6), so this is a slight drop in completeness for the answered run plus 1 zero-call.

### Q5 Saturday 28 Nov: 2/2 runs, 3/3 facts each (102-word Entry "This morning I was sent for to Mr. Downing...", created Learn the violin (now Won't do), created Send Mum a birthday card due 6 Dec). Correct, no invention. Before: the empty-day question (24 Oct) returned correctly "nothing"; not comparable.

### Q6 Passport: run 9 of 2 answered
Expected: open, due Tue 8 Dec, Comment 24 Nov "Photos first, then the form", Comment 3 Dec "Sent the form off this morning. Still waiting on the photos", no Journal mention. Run 9: all 4 present (4/4), no invention. Run 10: zero calls. Before (28 Oct): only "still open, due 1 Nov" (1/3 facts, no Comments) in 3 runs (1 in Russian); now clearly better when it runs (it used todo_read with comments).

### Q7 Comments this week (Mon 30 Nov to Fri 4 Dec): 2/2 runs, 9/9 Comments with exact quotes (invoice, Q4 report, council tax, bank, Priya, passport, dentist, Anika, Ring Grandma). No invented Comments. Weekday labels wrong: run 11 filed the invoice Comment (Tue 1 Dec) under "Wed 2 Dec" and run 12 shifted every day by one ("Mon 1 Dec" is Tue, "Wed 3 Dec" is Thu, "Thu 4 Dec" is Fri). No before to compare (the Comments could not be listed before).

## Summary scores
| Question | Before | After |
|---|---|---|
|last week|incomplete, no transitions/Comments|18/20 x3, but wrong window|
|last week + journal|no relating|content summarised, no relating; 1 of 2 runs zero-call|
|yesterday complete vs create|5/5 runs 6/6|1 run 5/6, 1 zero-call|
|Sat 28 Nov|n/a (Sat 24 Oct empty)|2/2 3/3|
|passport|1/3 facts|1 run 4/4, 1 zero-call|
|comments this week|n/a|2/2 9/9, weekdays wrong in 2/2|

## Suggestions
1. Zero-call (3/12) is the biggest issue: the Model claims it "couldn't access the tools". Strengthen the system prompt: "You always have Tools; never say you cannot access data; call `activity` first for any question about a period." Consider app-side: if the first Step has no Tool call and the question mentions a date/period/"did I", re-prompt once (a nudge was removed earlier; test a narrower one).
2. Define the period in PERIOD_PARAGRAPH: "the last week" = the 7 days ending today (include today), not the previous calendar week; "this week" = Mon (week start) to today; and tell the Model to state the range it used in the answer.
3. Put the weekday in each `activity` row (e.g. "Tue 2026-12-01") so the Model does not compute it (run 12 shifted all weekdays).
4. Row content: a created row should not carry the Task's current state ("now Won't do") as if it happened then; show state as of that event, or label the end state separately. It made "abandoned violin" appear on Sat in all three week answers.
5. Add to the prompt: "list every row kind that day (created, completed, moved, rescheduled, Comment); a Task created and completed the same day is both". Runs dropped single rows (shoes created, shoes completed, Anika created, passport Comment).
6. For the relate question: ask the Model to pair each Entry with the same-day Task rows explicitly, quoting the Entry's first words and ending with a plain "no content link" when none exists; the Q3 answer did the latter correctly.
7. Q4 note: Tasks created before midnight and completed after (Anika) are easy to misfile; keep timestamps in the row.

## Notes
- Next_offset paging not exercised (largest batch 42 rows); needs a day with more than 100 rows (the catch-up day, 134 changes, is 19 days back and not in this fixture's "recent" window).
- Processes started were killed; build artifacts in target/debug are untouched and the scratch data lives in the session scratchpad.
