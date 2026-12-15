# AI QA after the fixes: the `activity` Tool (branch feat/activity), 2026-12-04

Compared with `report.md` (run1, commit 57a48a5). Raw report: `run2/qa-after.md`.

## Method
Same as report.md: harness `ai_qa` (`--features seed`), variant `after`, the same 12 questions (6 x 2) as 12 fresh Conversations, on the same scratch seed (`seed_sandbox --base <scratchpad>/base --zone Asia/Kolkata`, as of Fri 2026-12-04; the harness copies it with `VACUUM INTO` and never writes it), Local AI Wrapper, model codex-luna. The real Sandbox and Production databases were not touched. The harness now prints a "Nudge retry" line per question (yes when the app sent the nudge).

Changes under test: prompt sentences (never claim no access, period definitions, state the range, go through every row, relate day by day), one app-side retry of a first Step with no Tool call, `status_now`, and `weekday` on each day group.

## Tool-call compliance
| # | Question | Tool calls | Steps | Retry |
|---|---|---|---|---|
|1|last week|activity 28 Nov-4 Dec, 48 rows, one batch, complete|3|no|
|2|last week|same|3|no|
|3|last week + journal|activity (same), 7 journal_read (2 refused: ids it mistyped)|5|no|
|4|last week + journal|activity (same), 7 journal_read (1 refused), todo_read|4|no|
|5|complete vs create yesterday|activity 3 Dec, 24 rows|2|no|
|6|same|same|2|no|
|7|Sat 28 Nov|activity 28 Nov, 3 rows|2|no|
|8|Sat 28 Nov|same|2|no|
|9|passport|activity words=passport, todo_search, journal_search|2|no|
|10|passport|activity, todo_search, journal_search, todo_read(comments)|3|no|
|11|comments this week|activity kinds=commented, 9 rows|2|no|
|12|comments this week|activity 30 Nov-4 Dec, 42 rows|3|yes|

Every `activity` batch was complete in one page again (max 48 rows), so `next_offset` paging is still unexercised.

## Before and after
| Measure | Before (report.md) | After |
|---|---|---|
| Runs with no Tool call and a false "no access" answer | 3 of 12 (25%) | 0 of 12 |
| Runs whose first Step made no Tool call | 3 | 1 (Q12), rescued by the nudge: the retry then called `activity` and answered |
| Period stated in the answer | not asked for | 12 of 12 answers that cover a period or day state it ("28 Nov - 4 Dec", "30 Nov - 4 Dec", "Yesterday (3 Dec)", "28 Nov 2026") |
| "last week" window | previous Mon-Sun (23-29 Nov) in 3 of 3 answered | trailing 7 days, 28 Nov - 4 Dec, in 4 of 4 |
| Weekday labels correct (answers that gave weekdays) | Q7: 0 of 2 | 6 of 7 (Q1-Q3 and Q11 x2 correct; Q4 shifted by one from "Mon 1 Dec" on) |
| "Abandoned violin" leak onto Sat 28 Nov | all 3 week answers | 0 of 4 (the Q7/Q8 answers say "created ... it is now marked Won't do", which is right) |

## Fact grading (headline facts; scored by hand against the 48 rows)
For "last week" the checklist is now 14 headline facts of 28 Nov - 4 Dec: Sat Entry, violin created, card created; Sun Entry, dentist created, bins completed; Priya Task moved; council tax rescheduled; violin Won't do; candles deleted; dry cleaning completed; Anika Task; Ring Grandma created/commented; bank call.

| Run | Question | Score | Notes |
|---|---|---|---|
|1|last week|9/14|"updated several tasks" hides moves, reschedule, Won't do, candles, bank|
|2|last week|10/14|has the Won't do and candles; moves and reschedules only as counts; dry cleaning put on Tue (done on Thu)|
|3|last week + journal|14/14|every headline fact, day by day, correct weekdays|
|4|last week + journal|9/14|weekdays shifted from Tue on ("Mon 1 Dec", "Thu 4 Dec" for Fri), no Won't do or candles|
|5|yesterday|6/6|Anika correctly "created, completed later"|
|6|yesterday|5/6|Anika only hedged ("does not show when it was completed")|
|7, 8|Sat 28 Nov|3/3 each|102-word Entry, violin created (now Won't do), card due 6 Dec|
|9, 10|passport|4/4 each|open, due 8 Dec, both Comments quoted (run1: 4/4 and zero-call)|
|11|comments this week|9/9|exact quotes, correct weekdays|
|12|comments this week|9/9 items|no quotes, the nudge was used|

Before the fixes: week 18/20, 18/20, 18/20 (on the wrong window), yesterday 5/6 + zero-call, passport 4/4 + zero-call, comments 9/9 x2. The scales differ (20 facts of 23-29 Nov before, 14 of 28 Nov - 4 Dec now), but the answers now cover the recent days instead of skipping the 4 busiest ones.

## Relating Entries to Tasks (Q3, Q4)
Both runs (2 of 2 answered, run1 had 1 of 2) read the Journal Entries and put each day's Entry beside that day's Task lines. Run 3 summarised Entries per day; run 4 ended with a general theme ("connects through work and accounts, errands, family") and run 3 with "broadly align". Neither says plainly that nothing connects, although this seed has no real content link. Better than run1, still weak on "say what connects them, or that nothing does".

## Remaining weaknesses
1. Detail loss in long ranges: runs 1, 2 and 4 summarise Thursday as "updated several tasks" instead of naming the move, reschedule, Won't do and delete.
2. Weekday errors persist in 1 of 7 labelled answers even with `weekday` in the data (run 4).
3. The relating answer still reads as themes, not a verdict.
4. Q3/Q4 passed journal ids it mistyped to `journal_read` (3 refusals, all recovered).
5. Q6 still hedges on a Task created and completed across midnight (3 Dec / 4 Dec).
6. Q12 gave no Comment quotes (counts and Task names only).
7. One zero-call in 12 now caught by the retry; the retry's reply text from the dropped first Step was streamed to the screen before being replaced (same as the existing correction turns).
8. Paging with `next_offset` is still unexercised.
