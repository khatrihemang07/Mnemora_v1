# AI QA, auto-fetch, AI rows left out, hedge retry: the `activity` Tool (feat/activity, uncommitted on 2b73e52), 2026-12-04

Raw report: `run4/qa-after.md`. Compared with `report-busy-days.md` (run3).

## Method
Same as report-busy-days.md: harness `ai_qa` (`--features seed`, variant `after`), the same scratch seed copy (`scratchpad/base`, as of Fri 2026-12-04, Asia/Kolkata; the harness copies it, real Sandbox/Production untouched), Local AI Wrapper, codex-luna, the same 14 questions (6 x 2 plus 2 extra "last week" repeats), plus 2 runs of "What did I ask you this week?" (16 fresh Conversations). Changes under test: (1) the Tool fetches batches itself up to 300 rows / 48 KB (also bounded by what the Run's 100,000-byte prompt budget has left) and an incomplete result starts with `NOT COMPLETE: N more, call activity again with offset=X`; (2) the AI Module's rows are left out unless `modules` names `ai` or `kinds` names an AI kind; (3) the first-Step retry also fires on hedging zero-call answers.

## Tool-call compliance
| # | Question | Calls | Steps | Retry |
|---|---|---|---|---|
|1|week|activity 28 Nov-4 Dec, 48 rows, 14,133 B, complete|3|yes (zero-call first Step)|
|2|week|same|2|no|
|3|week+journal|activity 48 rows (no journal_read)|2|no|
|4|week+journal|same|2|no|
|5|yesterday|activity 3 Dec modules=todo, 19 rows|2|no|
|6|yesterday|same|2|no|
|7|Sat 28 Nov|activity 3 rows|2|no|
|8|Sat 28 Nov|same|3|no|
|9|passport|activity words=passport 3 rows + todo_read|3|no|
|10|passport|activity + todo_search + journal_search|2|no|
|11|comments|activity kinds=commented, 9 rows|2|no|
|12|comments|activity modules=todo kinds=commented, 9 rows|3|yes|
|13|week|activity 48 rows, complete|2|no|
|14|week|same|2|no|
|15|asked this week|activity modules=ai, 15 rows|3|yes|
|16|asked this week|activity modules=ai, 16 rows|3|yes|

Zero-call final answers: 0 of 16 (before: 1 of 14, Q10). Full range requested in 6 of 6 week runs. The week is now 48 rows / 14.1 KB in one result without the AI rows (before 49-62 rows with the harness's own Conversations in it), so `NOT COMPLETE` and the 300-row / 48 KB cap were never reached live; they are covered by the command-layer tests only. The retries in Q1, Q12, Q15 and Q16 are on time-word questions (the old rule); none of the 16 runs exercised the new hedge phrases live (Q10, the run3 hedge, made Tool calls this time), so that part is covered by the unit and command-layer tests only.

## Fact grading, "last week" (the same 14 headline facts)
| Run | Score | Notes |
|---|---|---|
|1|14/14|weekdays given and correct; names every item with quotes of the comments|
|2|14/14|all facts; says "completed that day's (1 Dec) occurrence" of Water the plants (not in the rows)|
|3|14/14|ends with a verdict: "The activity shows no direct task linked to the journal entries" (before: themes only)|
|4|14/14|the whole answer is in Japanese for an English question (new failure, language drift); also says no clear Entry-Task link|
|13|14/14|"created and completed Pick up the dry cleaning" on 3 Dec (created 1 Dec); closing tally of kinds|
|14|14/14|"wrote three journal entries" on 2 Dec (two); Water the plants occurrences muddled; dry cleaning "created and completed" on 3 Dec|

Runs 1-4: 56/56 (100%) vs 54/56 (96%) in report-busy-days. All 6 week runs 84/84 (100%) vs 67/84 (80%); the Q14 apology (0/14) cannot happen now.

## Other questions
- Q5 5/6 and Q6 5/6 (before 5/6 and 6/6): Anika's task is listed as only created, no mention it was done on 4 Dec (the range is 3 Dec only).
- Q7, Q8 3/3 each; Q8 adds the times (08:05, 19:00, 21:00). Q7 now quotes the Entry text (before it omitted it) and the ids are right.
- Q9 4/4, Q10 4/4 (before 4/4 and a zero-call). Q10 omits the comment dates.
- Q11 9/9 with exact quotes and weekdays, Q12 9/9 with exact quotes and weekdays.
- Q15, Q16 (AI rows asked for with modules=ai): 7/7 and 7/7 distinct questions; the counts match what the harness asked (4 x "last week" in Q15, 2 each of the rest; Q16 two more asks of its own). Q15 says the question it is answering "failed" (it was still running when read; the row says "no answer yet"/failed), and Q16 says "the second attempt failed" of its own.

## Before and after
| Measure | report-busy-days | now |
|---|---|---|
| Week fact score, runs 1-4 | 14, 14, 13, 13 (/14) | 14, 14, 14, 14 |
| Week runs 13, 14 | 13/14, 0/14 (apology) | 14/14, 14/14 |
| Week runs missing detail ("several") | 0 of 6 | 0 of 6 |
| Zero-call final answers | 1 of 14 | 0 of 16 |
| Retry fired | 0 of 14 | 4 of 16 (all zero-call first Steps on time-word questions) |
| Rows for the week | 49-62 (grows, harness AI rows included) | 48, stable |
| Week result bytes | 14.4-16 KB, cut at the cap in 1 of 6 | 14.1 KB, complete in 6 of 6 |
| Paging needed | Q13 followed, Q14 did not | none needed |
| Relating Entries to Tasks | themes, no verdict | Q3, Q4 say nothing links them |
| Q5 / Q6 | 5/6, 6/6 | 5/6, 5/6 |
| Comments with quotes | 2 of 2 | 2 of 2 |
| AI rows in "what did I do" answers | 1 (harness noise "13 questions asked") | 0 |
| Abandoned-violin leak (Won't do on the wrong day) | 1 of 6 | 0 of 6 |
| "What did I ask you this week?" with AI rows | not run | 2 of 2, 7/7 |

## Remaining failures
1. Q4: answered in Japanese to an English question (language drift of the Model; the prompt says "in the language of the person's question").
2. Small date slips in the week answers: Water the plants occurrences (Q2, Q13, Q14), dry cleaning "created and completed" on 3 Dec (Q13, Q14), a third Entry on 2 Dec (Q14).
3. Q5/Q6: Anika's cross-midnight completion is still not stated (range is one day).
4. Q15/Q16: the answer treats the Run's own question as "failed" (its row still reads "no answer yet" while the Run is going).
5. Not shown live: `NOT COMPLETE` and the hedge retry (a week fits one result; no zero-call hedge occurred). A busier range than this seed would be needed.
