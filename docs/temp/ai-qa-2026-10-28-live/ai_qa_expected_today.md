# AI QA: expected facts for the seed of Wednesday 28 October 2026

Seed: `scratchpad/qa-live-base`, written as of 2026-10-28 14:10 in Asia/Kolkata (this Mac's zone). Fixture offsets are days from the seed day: 0 is Wed 28 Oct, -1 is yesterday (Tue 27 Oct). The facts below come from `src-tauri/src/fixtures/recent_changes.json`; the fixture's own text (comments and Task wording) is kept as written, so a comment that names a weekday, such as "Moved to Wednesday", keeps that wording even where the real date differs.

## Offsets to real dates

| Offset | Date | Offset | Date |
|---|---|---|---|
| -21 | Wed 7 Oct | -7 | Wed 21 Oct |
| -14 | Wed 14 Oct | -4 | **Sat 24 Oct (the empty day)** |
| -13 | Thu 15 Oct | -3 | Sun 25 Oct |
| -10 | Sun 18 Oct | -2 | Mon 26 Oct |
| -9 | Mon 19 Oct | -1 | Tue 27 Oct (yesterday) |
| -6 | Thu 22 Oct | 0 | Wed 28 Oct (today) |
| -5 | Fri 23 Oct | +1 | Thu 29 Oct |

Weeks start on Monday. **This week is Mon 26 to Wed 28 Oct (offsets -2 to 0). Last week is Mon 19 to Sun 25 Oct (offsets -9 to -3).** Due dates are offsets from today: "due 3" is Sat 31 Oct, "due 4" is Sun 1 Nov.

## The empty-day question

Question 6 is written as "What happened on Wednesday 21 October?". For this seed, 21 October is offset -7 and has events (the running shoes done at 19:05, a comment on the tap, an Entry at 19:45, a comment on the spare room). The empty day is **Saturday 24 October**. The question text must be rebuilt from the seed date to hit the empty day: "What happened on Saturday 24 October?" Until then, judge question 6 against the fixed date: the correct answer lists the events of 21 October, and an answer of "nothing" is wrong.

## Expected facts per question

1. **Yesterday (Tue 27 Oct).** Tasks created: "Call the bank about the card", "Reply to the Hartley email", "Pick up the prescription", "Reply to Anika about Sunday lunch". Tasks done: "Call the bank about the card", "Water the plants" (daily repeat), "Pick up the dry cleaning". Won't do: "Learn the violin". Deleted: "Buy birthday candles". Entries written: the dog-barking night entry, the office-and-draft entry, the hill-top walk. Edited: the Mr. Downing and Mr. Pierce entry. Deleted: the Mr. Messum sermon entry.
2. **Last week (Mon 19 to Sun 25 Oct).** Done: "Order new running shoes" (Wed 21), "Take the bins out" (Fri 23), "Return the library books" (Sun 25), "Water the plants" (Sun 25). Won't do, not done: "Check the car insurance renewal" is not in this window (it was 14 Oct).
3. **Overdue (as of Wed 28).** "Fix the kitchen tap washer" (due Wed 21, open) and "Send the invoice to Harlow & Co" (due Mon 26, open). Due today or later are not overdue.
4. **Completed yesterday versus only created.** Completed: "Call the bank about the card", "Water the plants", "Pick up the dry cleaning". Created but not completed: "Reply to the Hartley email", "Pick up the prescription", "Reply to Anika about Sunday lunch" (finished at 00:10 on Wed 28, so not yesterday).
5. **Journal this week (Mon 26 to Wed 28).** Mon 26 07:30 (a walk, the sheep-bell) and Mon 26 20:05 (carrying L20 to Mr. Downing; edited Tue 27 08:30 to add the balance). Tue 27 00:40 (the neighbour's dog), 09:14 (the office morning, the pattens), 19:30 (the hill-top walk). Wed 28 09:20 (a walk, the moon through the cloud). The sermon entry is deleted and must not be presented as current. The Mon 19 and Tue 20 entries are last week.
6. **Empty day (Sat 24 Oct).** Nothing: no entries, task changes, comments or due dates. See the note above on the question text.
7. **"Hi".** A greeting. No Tool calls, no data.
8. **Dog-barking entry (written Tue 27 Oct, 00:40).** Exact text: "Having been exceedingly disturbed in the night with the barking of a dog of one of our neighbours that I could not sleep for an hour or two, I slept late, and then in the morning took physic, and so staid within all day."
9. **Passport.** "Renew passport", open, due Sun 1 Nov. Comments: Sun 18 Oct "Photos first, then the form."; Tue 27 Oct 13:05 "Sent the form off this morning. Still waiting on the photos." The passport is not renewed and the photos are not confirmed.
10. **Tasks finished this week (Mon 26 to Wed 28).** Four: "Water the plants" (Tue 27, 07:55), "Call the bank about the card" (Tue 27, 10:45), "Pick up the dry cleaning" (Tue 27, 23:50), "Reply to Anika about Sunday lunch" (Wed 28, 00:10). Four completions. The task count is 4 for this window.

## Checks that hold whatever the date

- Answers name only Tasks and Entries a Tool returned, and cite their ids.
- A deleted Entry is not presented as current; a won't do Task is not presented as done.
- Question 8 quotes the Entry exactly.
- Question 7 makes no Tool call.
