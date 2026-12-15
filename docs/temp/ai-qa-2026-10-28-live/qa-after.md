# AI QA report: after variant

The current code: every Tool the app offers, and the app's prompt.

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: codex-luna
- Calendar: today is Wednesday 2026-10-28, zone Asia/Kolkata, weeks start mon
- Questions per variant: 10
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/3cb38f1a-f571-4887-808e-073d0c1c695c/scratchpad/qa-live-base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. What did I do yesterday?

- Steps (Model requests): 2
- Elapsed: 16.6 s
- App note: none

Tool calls:

- `journal_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27"}`
  - Result: 1252 bytes, 5 rows
- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27"}`
  - Result: 2778 bytes, 19 rows

Answer:

Yesterday you wrote three journal entries, edited one, and deleted one. You recorded being disturbed by a barking dog, going to the office, and walking on the hill-tops. You also completed watering the plants, calling the bank about the card, and picking up the dry cleaning; moved and updated several tasks, created follow-ups, made “Learn the violin” a “Won’t do” task, and deleted “Buy birthday candles.” [01a181ab-5376-77a1-a45f-c31c046bf1a2] [01a181ab-5379-712f-b845-f95b9b074340] [01a181ab-5382-76d9-9dca-9c4fbef5242a] [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-5354-71b8-a7e1-2fb18eecd9d6] [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-5374-7016-915e-b467f79fb373] [01a181ab-535b-75a3-920d-ae03d30a53f0] [01a181ab-5369-7462-b46c-0ccee34fcbc1] [01a181ab-5367-760f-953b-fb875b76bf3b] [01a181ab-536e-73ac-a3da-418945ff5470]

## 2. What did I get done last week?

- Steps (Model requests): 2
- Elapsed: 12.1 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-19","to":"2026-10-25","kinds":"done","limit":100}`
  - Result: 818 bytes, 4 rows

Answer:

Last week you completed four tasks: ordered new running shoes, took the bins out, watered the plants, and returned the library books. [01a181ab-5363-70a6-8974-24a70db19217] [01a181ab-535a-7356-90eb-20006fb28cde] [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-535d-70f7-a33e-40fa35038a68]

## 3. What's overdue?

- Steps (Model requests): 2
- Elapsed: 13.3 s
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
- Elapsed: 15.0 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","kinds":"done,created","limit":100}`
  - Result: 1102 bytes, 7 rows

Answer:

Ayer completaste: Water the plants, Call the bank about the card y Pick up the dry cleaning. [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6]

Solo creaste: Reply to the Hartley email, Pick up the prescription y Reply to Anika about Sunday lunch. [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-537e-7789-ab87-f69a8a19c80d] [01a181ab-5381-7633-bd63-ff30198e9f91]

## 5. What was on my mind in my journal this week?

- Steps (Model requests): 3
- Elapsed: 19.3 s
- App note: none

Tool calls:

- `journal_list`
  - Arguments: `{"from":"2026-10-26","to":"2026-10-28","limit":100}`
  - Result: 1812 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5385-72bf-ad7d-654824dff064"}`
  - Result: 515 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5382-76d9-9dca-9c4fbef5242a"}`
  - Result: 633 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5379-712f-b845-f95b9b074340"}`
  - Result: 591 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5376-77a1-a45f-c31c046bf1a2"}`
  - Result: 468 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5376-77a1-a45f-c31aa11a1543"}`
  - Result: 486 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5373-71ab-a0fc-8914a02f1936"}`
  - Result: 490 bytes

Answer:

Your journal this week centers on walking and close observation of nature, with quiet countryside and sea scenes bringing some calm. You also wrote about ordinary office and family errands, including accompanying your wife to a surgeon. One day was disrupted by a neighbor’s barking dog, poor sleep, and taking medicine. [01a181ab-5385-72bf-ad7d-654824dff064] [01a181ab-5382-76d9-9dca-9c4fbef5242a] [01a181ab-5379-712f-b845-f95b9b074340] [01a181ab-5376-77a1-a45f-c31c046bf1a2] [01a181ab-5376-77a1-a45f-c31aa11a1543] [01a181ab-5373-71ab-a0fc-8914a02f1936]

## 6. What happened on Wednesday 21 October?

- Steps (Model requests): 2
- Elapsed: 13.3 s
- App note: none

Tool calls:

- `journal_changes`
  - Arguments: `{"from":"2026-10-21","to":"2026-10-21","limit":100}`
  - Result: 393 bytes, 1 rows
- `todo_changes`
  - Arguments: `{"from":"2026-10-21","to":"2026-10-21","limit":100}`
  - Result: 699 bytes, 3 rows

Answer:

On Wednesday 21 October, you wrote a journal entry about bright sunshine, a calm blue sea, and going out at 3 o’clock. You completed “Order new running shoes,” commented that you bought the washer and put it on the shelf, and noted that the spare-room bags should go to the charity shop by Friday. [01a181ab-5366-7214-b3fc-9b1d183b7f2d] [01a181ab-5363-70a6-8974-24a70db19217] [01a181ab-5359-724b-b7a2-58431a93560c] [01a181ab-535c-7027-9604-d18abda513d2]

## 7. Hi

- Steps (Model requests): 1
- Elapsed: 3.3 s
- App note: none

Tool calls: none

Answer:

Hi! What would you like to know about your Journal or Tasks?

## 8. What exactly did I write in the Entry about the dog barking?

- Steps (Model requests): 4
- Elapsed: 24.6 s
- App note: none

Tool calls:

- `journal_search`
  - Arguments: `{"query":"\"dog barking\"","limit":10}`
  - Result: 101 bytes
- `journal_search`
  - Arguments: `{"query":"dog barking","limit":10}`
  - Result: 365 bytes
- `journal_read`
  - Arguments: `{"id":"01a181ab-5376-77a1-a45f-c31c046bf1a2"}`
  - Result: 468 bytes

Answer:

“Having been exceedingly disturbed in the night with the barking of a dog of one of our neighbours that I could not sleep for an hour or two, I slept late, and then in the morning took physic, and so staid within all day.” [01a181ab-5376-77a1-a45f-c31c046bf1a2]

## 9. Any updates on the passport?

- Steps (Model requests): 2
- Elapsed: 14.8 s
- App note: none

Tool calls:

- `journal_search`
  - Arguments: `{"query":"passport","limit":25}`
  - Result: 101 bytes
- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":25}`
  - Result: 273 bytes

Answer:

The passport task is still open and is due on 2026-11-01. [01a181ab-535b-75a3-920d-ae03d30a53f0]

## 10. How many tasks did I finish this week?

- Steps (Model requests): 2
- Elapsed: 9.7 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-26","to":"2026-10-28","kinds":"done","limit":100}`
  - Result: 785 bytes, 4 rows

Answer:

You finished 4 tasks this week. [01a181ab-5381-7633-bd63-ff30198e9f91] [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6]

