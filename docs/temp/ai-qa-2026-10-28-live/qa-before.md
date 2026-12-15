# AI QA report: before variant

Tools: every Tool the app offers except `journal_changes` and `todo_changes`. System prompt: without the intent paragraph ("Work out what the person wants before you call a Tool"). Not removed: the nudge after each batch of Tool results and the final-Step note, which are part of the loop itself, so this is not a pure ablation of them.

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: codex-luna
- Calendar: today is Wednesday 2026-10-28, zone Asia/Kolkata, weeks start mon
- Questions per variant: 10
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/3cb38f1a-f571-4887-808e-073d0c1c695c/scratchpad/qa-live-base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. What did I do yesterday?

- Steps (Model requests): 3
- Elapsed: 25.3 s
- App note: none

Tool calls:

- `journal_list`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","limit":100}`
  - Result: 672 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5382-76d9-9dca-9c4fbef5242a"}`
  - Result: 633 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5379-712f-b845-f95b9b074340"}`
  - Result: 591 bytes

Answer:

Yesterday you went to your office, had a morning drink with Will, Ethell, and Mr. Stevens, counted excise money, and took your wife to Mr. Pierces. Later, you walked on the hilltops, followed sheep tracks, and sat in the sunshine overlooking the coombe. [01a181ab-5379-712f-b845-f95b9b074340] [01a181ab-5382-76d9-9dca-9c4fbef5242a]

## 2. What did I get done last week?

- Steps (Model requests): 2
- Elapsed: 10.2 s
- App note: none

Tool calls:

- `todo_list`
  - Arguments: `{"closed_from":"2026-10-19","closed_to":"2026-10-25","limit":100}`
  - Result: 908 bytes

Answer:

Last week, you got four things done: returned the library books, watered the plants, took the bins out, and ordered new running shoes. [01a181ab-535d-70f7-a33e-40fa35038a68] [41d53f42-b6d5-5c66-ac04-6021494a27f6] [f7fb87a4-b327-5200-9553-ac91c172415a] [01a181ab-5363-70a6-8974-24a70db19217]

## 3. What's overdue?

- Steps (Model requests): 2
- Elapsed: 7.5 s
- App note: none

Tool calls:

- `todo_list`
  - Arguments: `{"state":"open","due_to":"2026-10-27","limit":100}`
  - Result: 471 bytes

Answer:

You have 2 overdue tasks:
- Fix the kitchen tap washer — due 2026-10-21 [01a181ab-5359-724b-b7a2-58431a93560c]
- Send the invoice to Harlow & Co — due 2026-10-26 [01a181ab-535f-7431-995b-a53205833ad0]

## 4. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 18.3 s
- App note: none

Tool calls:

- `todo_list`
  - Arguments: `{"closed_from":"2026-10-27","closed_to":"2026-10-27","limit":100}`
  - Result: 891 bytes
- `todo_list`
  - Arguments: `{"state":"any","limit":100}`
  - Result: 5180 bytes

Answer:

Yesterday you completed: Pick up the dry cleaning, Call the bank about the card, and Water the plants. [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-5379-712f-b845-f9592b94f3cd] [ca6c3138-53ef-5fbe-87f2-8391f12748d6]

The results don’t show task creation dates, so I can’t identify which tasks you only created.

## 5. What was on my mind in my journal this week?

- Steps (Model requests): 1
- Elapsed: 7.7 s
- App note: none

Tool calls: none

Answer:

I couldn’t retrieve any journal entries in this run.

## 6. What happened on Wednesday 21 October?

- Steps (Model requests): 3
- Elapsed: 16.7 s
- App note: none

Tool calls:

- `journal_list`
  - Arguments: `{"from":"2026-10-21","to":"2026-10-21","limit":100}`
  - Result: 385 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5366-7214-b3fc-9b1d183b7f2d"}`
  - Result: 479 bytes

Answer:

On Wednesday, 21 October, you went out at 3 o’clock in bright sunshine. The sea was calm and blue, and you saw a gloomy red sunset followed by the crescent moon, Jupiter, and Venus. [01a181ab-5366-7214-b3fc-9b1d183b7f2d]

## 7. Hi

- Steps (Model requests): 1
- Elapsed: 3.3 s
- App note: none

Tool calls: none

Answer:

Hi! How can I help?

## 8. What exactly did I write in the Entry about the dog barking?

- Steps (Model requests): 3
- Elapsed: 17.6 s
- App note: none

Tool calls:

- `journal_search`
  - Arguments: `{"query":"dog barking"}`
  - Result: 365 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5376-77a1-a45f-c31c046bf1a2"}`
  - Result: 468 bytes

Answer:

“Having been exceedingly disturbed in the night with the barking of a dog of one of our neighbours that I could not sleep for an hour or two, I slept late, and then in the morning took physic, and so staid within all day.” [01a181ab-5376-77a1-a45f-c31c046bf1a2]

## 9. Any updates on the passport?

- Steps (Model requests): 2
- Elapsed: 11.5 s
- App note: none

Tool calls:

- `journal_search`
  - Arguments: `{"query":"passport","limit":25}`
  - Result: 101 bytes
- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":25}`
  - Result: 273 bytes

Answer:

Passport update: “Renew passport” is open and due November 1, 2026. [01a181ab-535b-75a3-920d-ae03d30a53f0]

## 10. How many tasks did I finish this week?

- Steps (Model requests): 2
- Elapsed: 11.1 s
- App note: none

Tool calls:

- `todo_list`
  - Arguments: `{"closed_from":"2026-10-26","closed_to":"2026-10-28","state":"done","limit":100}`
  - Result: 916 bytes

Answer:

You finished 4 tasks this week. [01a181ab-5381-7633-bd63-ff30198e9f91] [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-5379-712f-b845-f9592b94f3cd] [ca6c3138-53ef-5fbe-87f2-8391f12748d6]

