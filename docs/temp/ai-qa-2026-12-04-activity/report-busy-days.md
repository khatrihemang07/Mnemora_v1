# AI QA, busy-day counts and "name every item" prompt: the `activity` Tool (feat/activity, 2b73e52), 2026-12-04

Raw report: `run3/qa-after.md`. Compared with `report-after-fixes.md` (run2).

## Method
Same as report-after-fixes.md: harness `ai_qa` (`--features seed`, variant `after`), the same scratch seed copy (`scratchpad/base`, as of Fri 2026-12-04, Asia/Kolkata; harness copies it, real Sandbox/Production untouched), Local AI Wrapper, codex-luna, the same 6 questions x 2, plus 2 extra repeats of "What did I do in the last week?" (14 fresh Conversations). Changes under test: prompt "Never summarise as 'several' or 'a few': name each item, at most one line per item", per-day counts by kind in each day group, Tool description "Each day carries its own counts by kind; check your answer covers them."

## Tool-call compliance
| # | Question | Calls | Steps | Retry |
|---|---|---|---|---|
|1|week|activity 28 Nov-4 Dec, 49 rows, 1 batch|3|no|
|2|week|same, 50 rows|2|no|
|3|week+journal|activity 51 rows, 8 journal_read (1 refused: a task id)|3|no|
|4|week+journal|activity 52 rows, 8 journal_read (1 refused, tried twice)|3|no|
|5|yesterday|activity 3 Dec, 24 rows|2|no|
|6|yesterday|activity 3 Dec modules=todo, 19 rows|2|no|
|7|Sat 28 Nov|activity 28 Nov, 3 rows|4 (note: "reply Mnemora could not read", still answered)|no|
|8|Sat 28 Nov|same|2|no|
|9|passport|activity words=passport 1970-04 Dec, 4 rows|2|no|
|10|passport|NONE|1|no (retry did not fire)|
|11|comments|activity kinds=commented, 9 rows|2|no|
|12|comments|same|2|no|
|13|week|activity 55 rows + activity offset=55 (6 rows): paged, full range|4|no|
|14|week|activity 56 rows, then stopped; app note "first 56 of 62 changes; the rest was not read"|3|no|

Zero-call: 1 of 14 (Q10, "I couldn't verify any passport updates"; not a false "no access" claim, but no retry fired). Full range requested in 6 of 6 week runs; every batch read in 5 of 6 (Q14 did not follow next_offset). Paging was exercised for the first time (Q13 followed it, Q14 did not). Row counts for the same range rose 49 -> 56 across the run; Q13 says "13 questions asked in Mnemora", so the harness's own Conversations seem to land in the activity (harness artifact, not confirmed).

## Fact grading, "last week" (the same 14 headline facts)
| Run | Score | Notes |
|---|---|---|
|1|14/14|all facts; per-line names; no weekdays given; the deleted journal entry cites the dry-cleaning task id|
|2|14/14|weekdays all correct; Thursday names move, reschedule (5->7 Dec), P1, Won't do, delete|
|3|13/14|missing the bank call; weekdays correct; ends with themes ("clearest relationship...") not a verdict, and says the walks match no task|
|4|13/14|council tax reschedule only "commented"; says "its priority was changed" on Water the plants (it was the invoice)|
|13|13/14|missing council tax; Won't do for the violin also placed on Sun 29 Nov (wrong); "Water the plants completed 1 and 2 Dec" contradicts its own "skipped 2 Dec"; "a later occurrence completed on 4 Dec" unsupported; "13 questions asked in Mnemora" is harness noise|
|14|0/14|apology, no answer, because the batch was cut at 56 of 62 and it did not page|

Runs 1-4: 54/56 (96%) vs 42/56 (75%) in report-after-fixes (9, 10, 14, 9). Over all 6 week runs 67/84 (80%), 67/70 (96%) of the five that answered.

## Other questions
- Q5 5/6 (Anika listed as only created, no mention it was done on 4 Dec), Q6 6/6 (Anika "already marked done"). Before: 6/6 and 5/6.
- Q7, Q8 3/3 each. Q7 omits the Entry text (just "written at 08:05") and gives the violin id wrongly (c8f8 for c8f9).
- Q9 4/4, Q10 zero-call (before: 4/4 x2).
- Q11 9/9 with exact quotes (before 9/9 items, no quotes in Q12), Q12 9/9 with correct weekdays.

## Before and after
| Measure | report-after-fixes | now |
|---|---|---|
| Week fact score, runs 1-4 | 9, 10, 14, 9 (/14) | 14, 14, 13, 13 |
| Week runs missing detail ("updated several tasks") | 3 of 4 | 0 of 6 |
| "several" / "a few" occurrences | 1 | 0 |
| Zero-call runs | 1 of 12 (rescued by retry) | 1 of 14 (retry did not fire) |
| Range stated | 12 of 12 | all answered runs state a period or date |
| Weekday correct (labelled answers) | 6 of 7 | Q2, Q3, Q12 correct, 3 of 3 (Q1, Q4, Q11, Q13 use dates only) |
| Comments with quotes | 1 of 2 runs | 2 of 2 |
| Paging exercised | no | yes: Q13 followed, Q14 did not |
| Abandoned-violin leak | 0 of 4 | 1 of 6 (Q13, on Sun 29 Nov) |

## Remaining failures
1. Q14: the Tool cut the batch at 56 of 62 changes (byte cap, not the 100 limit); the Model did not request `offset=56` and apologised instead of answering. The same situation in Q13 went right. The 14.4-16 KB batches now sit near the cap, so the busy-day counts made the week answers more complete but the output larger.
2. Q10 zero-call, no nudge retry.
3. Wrong dates/ids: Q13 violin Won't do on 29 Nov, journal-entry and task ids mixed up (Q1, Q3/Q4 refusals, Q7, Q6).
4. Relating Entries to Tasks is still themes, not "nothing links".
5. Q5: Anika's cross-midnight completion still not stated.

## Suggestion
When the Tool output is truncated, put the next step at the top of the output (e.g. "NOT COMPLETE: 6 more changes, call again with offset=56") as well as in the app note, or let the app auto-fetch the rest, or raise the byte cap so a week fits one batch. Consider counting the AI module's own rows out of the user-facing activity in the harness.
