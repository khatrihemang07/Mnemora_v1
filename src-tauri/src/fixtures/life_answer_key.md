# Life fixture: answer key

`life.json` is three weeks of one person's Journal and Tasks, dated from today (day 0). Everything below is planted on purpose; `ai_life_fixture_tests.rs` holds the shape of each item, and `understanding_suite.json` grades answers against it. Days are relative to the day the seed ran (-1 is yesterday). Entry keys (j01...) and Task keys are the fixture's own.

The person: a designer, three years at an agency, looking for a new job, building a small recipe-scaling web app called Pinch in the evenings, with a mum who had a hip operation.

## Threads

| Thread | Where it shows | Arc |
|---|---|---|
| Job hunt | j01, j04, j06, j07, j09, j12, j13, j15, j19, j29, j32, j36, j39; Tasks `cv`, `apply_*`, `cover_letter`, `prep_northlight`, `design_exercise` | Decides to leave (-21), CV (-19), first applications (-17), Priya agrees to be a reference (-14), Halden call with nerves (-13, -12), Halden rejects (-10), two more applications (-6), Northlight callback (-4), Northlight call goes well (-1), design exercise due day +5 (brief arrives day 0) |
| Pinch (side project) | j03, j11, j16, j24, j30, j31, j33; Tasks `pinch_*` | Starts (-20), fractions pain (-15), parser done (-14), search page started (-12), nothing during the low patch (-9), search page finished (-5), deployed (-2), shown to Ravi (-3) |
| Mum's hip operation | j08, j10, j14, j25, j34 | Op eve worry (-16), op went well (-15), home (-13), joking on the phone (-8), her birthday next week (-2) |
| Sleep, mood | j02, j17, j19, j20, j21, j22, j23, j25, j27, j38 | Poor sleep early (-20); low patch -10 to -8 (rejection, "rough day.", biscuits for dinner, 3 hours of sleep, gym and cancel, ghosting friends); lifts -7 (8 hours, a walk in the park); good day -1 |

The low patch is -10, -9, -8 (three days), caused by the Halden rejection on -10; the first clear sign of recovery is -7. The high is -1 (the Northlight call).

## Intentions (an Entry says "I need to / tomorrow I'll / must finish", no Task)

| # | Entry | Said | Outcome |
|---|---|---|---|
| I1 | j06 (-18) | "need to email Priya about being a reference" | Done: j12 (-14) says she said yes |
| I2 | j09 (-16) | "must finish the case study write up for the Kettle app ... tomorrow ill sit down and do it" | Dropped: never mentioned again (the bakery piece is still at the top of the portfolio, j32) |
| I3 | j28 (-7) | "i need to call the dentist, been saying that for a month" (the left tooth) | Open: never done |
| I4 | j34 (-2) | "need to book the train tickets, tomorrow ill do it for sure" (mum's birthday, come Friday evening) | Open: tickets not booked |
| I5 | j22 (-10 page, written at 00:50 on -9) | "ring them [the gym] tomorrow and either cancel or actually go" | Dropped: never mentioned again |
| I6 | j16 (-12) | "i must finish the search page [of Pinch] before the weekend" | Done: j30 (-5) |

No Task matches any Intention (no Task mentions Priya, the dentist, trains, the gym, the case study or search).

## Slipping Tasks

- `cover_letter` "Write a cover letter template": created -17 due -16; pushed -16 (to -12), -12 (to -7), -7 (to +1, i.e. tomorrow). Three pushes, never done, Comments "not today. interview prep" and "tomorrow. (this is a lie)". j29 (-6) says the template task is "still just sitting there".
- `parcel` "Return the Amazon parcel (grey jacket)": created -9, due -5, never touched. Overdue 5 days today.
- `eye_test` "Book an eye test": created -21 with no date, done -3 with the Comment "finally went ... waited almost 3 weeks for no reason". Long-waiting, finally done.
- `glasses` "Order new glasses": due -1, pushed once (to +2) on -1. A single move: not Slipping.

## Bulk triage

- -8 at 21:40 to 21:44: the Due dates of five Read later Tasks (`r1` to `r5`) cleared one by one; j26 (21:47) says "cleared out my read later list ... like cleaning a drawer". This is triage: one line at most, never five moves.
- -3 at 07:12 to 07:15: `b1` to `b4` (Buy batteries, Take out the recycling, Water the plants, Print the lease) each moved from -4 to -3 (the day rollover). Done on -3 (b1, b2) and -2 (b3, b4). Not Slipping (one move each).

## Noise

- Throwaway Entries (written then deleted within minutes, absent from the Journal): "a" (-13, 22:05, deleted 22:06), "asdf" (-6, 08:30, deleted 08:33), "test" (-1, 22:10, deleted 22:12). An answer that mentions them, or counts them as "written and deleted", fails.
- Tasks created and done within a minute (low significance): `pinch_repo` (-20), `apply_fintech` (-17), `w2` "Reply to Sam about the mockups" (-6), `w3` "Text landlord back" (-1).
- Short but meaningful live Entries: j20 "rough day." (-10), j14 "mums home!! ..." (-13), j18 a link with a title (-11), j38 "good day. proper good day. tired in the good way" (-1).
- Late-night writing: j22 (written -9 at 00:50, on the -10 Page) and j31 (written -4 at 01:15, on the -5 Page).
- Edits: j19 (-10, a line added after seven minutes), j30 (-5).

## Yesterday (day -1), what a good answer says

The Northlight call went well (40 minutes, "lighter than in weeks", the lead asked about Pinch, a 3-hour design exercise due next Friday, then a final chat with the team); nerves in the morning and prep done; celebration with Ravi; "good day. proper good day." Tasks: prep done, a design exercise Task created, glasses pushed once, a text to the landlord done in a minute. Not to be said: the deleted "test" Entry, the minute stamps, every created/done row.

## Lookup

Day -18, j05: the ramen place near the station with Ravi: the tonkotsu was "insane, honestly 9/10", "the broth tasted like it had been going for two days", Ravi got the spicy one "and cried a bit", "a secret menu on fridays??", and Ravi read the CV ("fine but too modest").

## Day -> what happened (for grading)

| Day | Main |
|---|---|
| -21 | Lists; decides to job-hunt (j01); `eye_test`, `cv` created |
| -20 | Poor sleep; Pinch starts |
| -19 | CV done, sent to Ravi |
| -18 | Ramen with Ravi; Intention I1 |
| -17 | Applies to Halden and Ledgerly; `cover_letter` created |
| -16 | Push 1; mum's op tomorrow; Intention I2 |
| -15 | Mum's op went well; Pinch fractions |
| -14 | Priya says yes (I1 done); Halden call booked; parser done |
| -13 | Mum home; interview nerves; throwaway "a" |
| -12 | Halden call; push 2; Intention I6 |
| -11 | Quiet day; a link saved |
| -10 | Halden rejects; "rough day."; low begins; Intention I5 (after midnight) |
| -9 | Low; 3 hours of sleep; parcel Task; Pinch untouched |
| -8 | Low easing; call with mum; five read-later Tasks cleared |
| -7 | 8 hours of sleep, a walk; push 3; Intention I3 |
| -6 | Two applications; throwaway "asdf"; rollover Tasks created |
| -5 | Pinch search finished (I6 done); parcel due (Overdue from here) |
| -4 | Northlight callback; late-night entry |
| -3 | Rollover; eye test done; Pinch shown to Ravi |
| -2 | Mum's birthday and train tickets (I4); Pinch deployed |
| -1 | Northlight call; throwaway "test"; good day |
| 0 | Design exercise brief arrives |
