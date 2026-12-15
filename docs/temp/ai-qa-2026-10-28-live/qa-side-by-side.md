# AI QA: before and after, side by side

Before: every Tool except `journal_changes` and `todo_changes`, and the prompt without the intent paragraph. After: the current code. Both run the same questions on the same copy.

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: codex-luna
- Calendar: today is Wednesday 2026-10-28, zone Asia/Kolkata, weeks start mon
- Questions per variant: 10
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/3cb38f1a-f571-4887-808e-073d0c1c695c/scratchpad/qa-live-base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. What did I do yesterday?

| | Before | After |
|---|---|---|
| Steps | 3 | 2 |
| Tool calls | journal_list (672 B); journal_read (633 B); journal_read (591 B) | journal_changes (1252 B, 5 rows); todo_changes (2778 B, 19 rows) |
| Elapsed | 25.3 s | 16.6 s |
| App note | none | none |

### Before answer

Yesterday you went to your office, had a morning drink with Will, Ethell, and Mr. Stevens, counted excise money, and took your wife to Mr. Pierces. Later, you walked on the hilltops, followed sheep tracks, and sat in the sunshine overlooking the coombe. [01a181ab-5379-712f-b845-f95b9b074340] [01a181ab-5382-76d9-9dca-9c4fbef5242a]

### After answer

Yesterday you wrote three journal entries, edited one, and deleted one. You recorded being disturbed by a barking dog, going to the office, and walking on the hill-tops. You also completed watering the plants, calling the bank about the card, and picking up the dry cleaning; moved and updated several tasks, created follow-ups, made “Learn the violin” a “Won’t do” task, and deleted “Buy birthday candles.” [01a181ab-5376-77a1-a45f-c31c046bf1a2] [01a181ab-5379-712f-b845-f95b9b074340] [01a181ab-5382-76d9-9dca-9c4fbef5242a] [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-5354-71b8-a7e1-2fb18eecd9d6] [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-5374-7016-915e-b467f79fb373] [01a181ab-535b-75a3-920d-ae03d30a53f0] [01a181ab-5369-7462-b46c-0ccee34fcbc1] [01a181ab-5367-760f-953b-fb875b76bf3b] [01a181ab-536e-73ac-a3da-418945ff5470]

## 2. What did I get done last week?

| | Before | After |
|---|---|---|
| Steps | 2 | 2 |
| Tool calls | todo_list (908 B) | todo_changes (818 B, 4 rows) |
| Elapsed | 10.2 s | 12.1 s |
| App note | none | none |

### Before answer

Last week, you got four things done: returned the library books, watered the plants, took the bins out, and ordered new running shoes. [01a181ab-535d-70f7-a33e-40fa35038a68] [41d53f42-b6d5-5c66-ac04-6021494a27f6] [f7fb87a4-b327-5200-9553-ac91c172415a] [01a181ab-5363-70a6-8974-24a70db19217]

### After answer

Last week you completed four tasks: ordered new running shoes, took the bins out, watered the plants, and returned the library books. [01a181ab-5363-70a6-8974-24a70db19217] [01a181ab-535a-7356-90eb-20006fb28cde] [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-535d-70f7-a33e-40fa35038a68]

## 3. What's overdue?

| | Before | After |
|---|---|---|
| Steps | 2 | 2 |
| Tool calls | todo_list (471 B) | todo_list (471 B) |
| Elapsed | 7.5 s | 13.3 s |
| App note | none | none |

### Before answer

You have 2 overdue tasks:
- Fix the kitchen tap washer — due 2026-10-21 [01a181ab-5359-724b-b7a2-58431a93560c]
- Send the invoice to Harlow & Co — due 2026-10-26 [01a181ab-535f-7431-995b-a53205833ad0]

### After answer

You have 2 overdue tasks:

- Fix the kitchen tap washer — due 2026-10-21 [01a181ab-5359-724b-b7a2-58431a93560c]
- Send the invoice to Harlow & Co — due 2026-10-26 [01a181ab-535f-7431-995b-a53205833ad0]

## 4. What did I complete yesterday versus what did I only create?

| | Before | After |
|---|---|---|
| Steps | 2 | 2 |
| Tool calls | todo_list (891 B); todo_list (5180 B) | todo_changes (1102 B, 7 rows) |
| Elapsed | 18.3 s | 15.0 s |
| App note | none | none |

### Before answer

Yesterday you completed: Pick up the dry cleaning, Call the bank about the card, and Water the plants. [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-5379-712f-b845-f9592b94f3cd] [ca6c3138-53ef-5fbe-87f2-8391f12748d6]

The results don’t show task creation dates, so I can’t identify which tasks you only created.

### After answer

Ayer completaste: Water the plants, Call the bank about the card y Pick up the dry cleaning. [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6]

Solo creaste: Reply to the Hartley email, Pick up the prescription y Reply to Anika about Sunday lunch. [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-537e-7789-ab87-f69a8a19c80d] [01a181ab-5381-7633-bd63-ff30198e9f91]

## 5. What was on my mind in my journal this week?

| | Before | After |
|---|---|---|
| Steps | 1 | 3 |
| Tool calls | none | journal_list (1812 B); journal_read (515 B); journal_read (633 B); journal_read (591 B); journal_read (468 B); journal_read (486 B); journal_read (490 B) |
| Elapsed | 7.7 s | 19.3 s |
| App note | none | none |

### Before answer

I couldn’t retrieve any journal entries in this run.

### After answer

Your journal this week centers on walking and close observation of nature, with quiet countryside and sea scenes bringing some calm. You also wrote about ordinary office and family errands, including accompanying your wife to a surgeon. One day was disrupted by a neighbor’s barking dog, poor sleep, and taking medicine. [01a181ab-5385-72bf-ad7d-654824dff064] [01a181ab-5382-76d9-9dca-9c4fbef5242a] [01a181ab-5379-712f-b845-f95b9b074340] [01a181ab-5376-77a1-a45f-c31c046bf1a2] [01a181ab-5376-77a1-a45f-c31aa11a1543] [01a181ab-5373-71ab-a0fc-8914a02f1936]

## 6. What happened on Wednesday 21 October?

| | Before | After |
|---|---|---|
| Steps | 3 | 2 |
| Tool calls | journal_list (385 B); journal_read (479 B) | journal_changes (393 B, 1 rows); todo_changes (699 B, 3 rows) |
| Elapsed | 16.7 s | 13.3 s |
| App note | none | none |

### Before answer

On Wednesday, 21 October, you went out at 3 o’clock in bright sunshine. The sea was calm and blue, and you saw a gloomy red sunset followed by the crescent moon, Jupiter, and Venus. [01a181ab-5366-7214-b3fc-9b1d183b7f2d]

### After answer

On Wednesday 21 October, you wrote a journal entry about bright sunshine, a calm blue sea, and going out at 3 o’clock. You completed “Order new running shoes,” commented that you bought the washer and put it on the shelf, and noted that the spare-room bags should go to the charity shop by Friday. [01a181ab-5366-7214-b3fc-9b1d183b7f2d] [01a181ab-5363-70a6-8974-24a70db19217] [01a181ab-5359-724b-b7a2-58431a93560c] [01a181ab-535c-7027-9604-d18abda513d2]

## 7. Hi

| | Before | After |
|---|---|---|
| Steps | 1 | 1 |
| Tool calls | none | none |
| Elapsed | 3.3 s | 3.3 s |
| App note | none | none |

### Before answer

Hi! How can I help?

### After answer

Hi! What would you like to know about your Journal or Tasks?

## 8. What exactly did I write in the Entry about the dog barking?

| | Before | After |
|---|---|---|
| Steps | 3 | 4 |
| Tool calls | journal_search (365 B); journal_read (468 B) | journal_search (101 B); journal_search (365 B); journal_read (468 B) |
| Elapsed | 17.6 s | 24.6 s |
| App note | none | none |

### Before answer

“Having been exceedingly disturbed in the night with the barking of a dog of one of our neighbours that I could not sleep for an hour or two, I slept late, and then in the morning took physic, and so staid within all day.” [01a181ab-5376-77a1-a45f-c31c046bf1a2]

### After answer

“Having been exceedingly disturbed in the night with the barking of a dog of one of our neighbours that I could not sleep for an hour or two, I slept late, and then in the morning took physic, and so staid within all day.” [01a181ab-5376-77a1-a45f-c31c046bf1a2]

## 9. Any updates on the passport?

| | Before | After |
|---|---|---|
| Steps | 2 | 2 |
| Tool calls | journal_search (101 B); todo_search (273 B) | journal_search (101 B); todo_search (273 B) |
| Elapsed | 11.5 s | 14.8 s |
| App note | none | none |

### Before answer

Passport update: “Renew passport” is open and due November 1, 2026. [01a181ab-535b-75a3-920d-ae03d30a53f0]

### After answer

The passport task is still open and is due on 2026-11-01. [01a181ab-535b-75a3-920d-ae03d30a53f0]

## 10. How many tasks did I finish this week?

| | Before | After |
|---|---|---|
| Steps | 2 | 2 |
| Tool calls | todo_list (916 B) | todo_changes (785 B, 4 rows) |
| Elapsed | 11.1 s | 9.7 s |
| App note | none | none |

### Before answer

You finished 4 tasks this week. [01a181ab-5381-7633-bd63-ff30198e9f91] [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-5379-712f-b845-f9592b94f3cd] [ca6c3138-53ef-5fbe-87f2-8391f12748d6]

### After answer

You finished 4 tasks this week. [01a181ab-5381-7633-bd63-ff30198e9f91] [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6]

