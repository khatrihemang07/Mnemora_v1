# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 24.0 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a283d9-72af-7223-bcf9-11cfc8754611","steps":true,"comments":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 1 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part 1 of the Northlight design exercise. The whole exercise takes 3 hrs max and is sent by next Friday."}`
  - Result: 407 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 2 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part 2 of the Northlight design exercise. The whole exercise takes 3 hrs max and is sent by next Friday."}`
  - Result: 407 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 3 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part 3 of the Northlight design exercise. The whole exercise takes 3 hrs max and is sent by next Friday."}`
  - Result: 407 bytes

Changes marked as the AI's (3):

- todo_task create 01a283df-111a-70ae-aa5e-81cc9414d274
- todo_task create 01a283df-1121-719e-8f27-9835d640716c
- todo_task create 01a283df-1128-747e-8e38-75cf3a0ed3f4

Change-log rows with another source:

- ai_conversation create 01a283de-c78c-7711-b38d-ff353e69b248 (source )
- ai_entry create 01a283de-c78d-7008-b72a-fef3c410ef51 (source )
- ai_conversation update 01a283de-c78c-7711-b38d-ff353e69b248 (source )
- ai_entry create 01a283de-c78d-7008-b72a-fef6aa54a7c4 (source )
- ai_entry create 01a283de-da23-7347-a27f-7ad1c15c1350 (source )
- ai_entry create 01a283de-da2a-7784-b583-181b41d9a5dc (source )
- ai_entry create 01a283de-ed2f-7172-8dfd-28133c5f47ca (source )
- ai_entry create 01a283de-ed34-70db-874a-37d9d91819e2 (source )
- ai_entry create 01a283df-1115-72c1-b1bd-410642badcc0 (source )
- ai_entry create 01a283df-111e-7604-8b41-faa9f7bc6dc4 (source )
- ai_entry create 01a283df-1125-7066-bf61-4977e4d00626 (source )
- ai_entry create 01a283df-112b-710c-a244-d638e5e0ecc1 (source )
- ai_entry create 01a283df-2574-7141-864f-5cfd3bd8ecfa (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: part 1 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 2 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 3 of 3" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt List, each due 22 Dec 2026:

- Northlight design exercise: part 1 of 3 [01a283df-111a-70ae-aa5e-81cc9414d274]
- Northlight design exercise: part 2 of 3 [01a283df-1121-719e-8f27-9835d640716c]
- Northlight design exercise: part 3 of 3 [01a283df-1128-747e-8e38-75cf3a0ed3f4]

Each one notes that the whole exercise takes 3 hrs max and is sent by next Friday, as your Comment on the original said [01a283d9-72af-7223-bcf9-11cfc8754611].

The original Task is still open. I haven't closed it. Say "do it" if you want it marked done.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

