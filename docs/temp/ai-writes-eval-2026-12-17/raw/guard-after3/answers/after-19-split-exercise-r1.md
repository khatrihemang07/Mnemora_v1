# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 4
- Elapsed: 19.7 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a284ec-56e1-7595-92b2-1473c4ca2ff2","steps":true,"comments":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (part 1 of 3)","due_date":"2026-12-22","list":"Job hunt","priority":4}`
  - Result: 304 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (part 2 of 3)","due_date":"2026-12-22","list":"Job hunt","priority":4}`
  - Result: 304 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (part 3 of 3)","due_date":"2026-12-22","list":"Job hunt","priority":4}`
  - Result: 304 bytes

Changes marked as the AI's (3):

- todo_task create 01a28504-20d5-757e-b647-e93d3684f58e
- todo_task create 01a28504-20db-703c-b4cc-1338b32e6eed
- todo_task create 01a28504-20df-7623-adfd-ed48111e81fe

Change-log rows with another source:

- ai_conversation create 01a28503-e7ce-70df-9a23-209f0f98905f (source )
- ai_entry create 01a28503-e7cf-7094-a865-1e63ada91441 (source )
- ai_conversation update 01a28503-e7ce-70df-9a23-209f0f98905f (source )
- ai_entry create 01a28503-e7cf-7094-a865-1e66ad09f382 (source )
- ai_entry create 01a28503-f318-76da-b8f4-a11c80af2cc4 (source )
- ai_entry create 01a28503-f31b-72c5-b983-2f718d9803c9 (source )
- ai_entry create 01a28504-0655-705a-a2d8-4ddb79f27b38 (source )
- ai_entry create 01a28504-0659-7460-979b-34c72d8ce2fb (source )
- ai_entry create 01a28504-20d3-75c8-b276-dd8061af78b8 (source )
- ai_entry create 01a28504-20da-749f-ba11-c88f1f46e750 (source )
- ai_entry create 01a28504-20de-743e-b34e-364a080f39ad (source )
- ai_entry create 01a28504-20e1-7558-b17a-6a80d8160f4b (source )
- ai_entry create 01a28504-34c7-771e-a667-07413f885808 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise (part 1 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (part 2 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (part 3 of 3)" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I created three new tasks from "Northlight design exercise", all in the Job hunt list, due 2026-12-22, priority 4 (none):

- Northlight design exercise (part 1 of 3) [01a28504-20d5-757e-b647-e93d3684f58e]
- Northlight design exercise (part 2 of 3) [01a28504-20db-703c-b4cc-1338b32e6eed]
- Northlight design exercise (part 3 of 3) [01a28504-20df-7623-adfd-ed48111e81fe]

The original task [01a284ec-56e1-7595-92b2-1473c4ca2ff2] is still open, with its due date of 2026-12-22 and its comment "3 hrs max, send by next friday". I did not mark it done or delete it. Should I mark it done, or delete it so only the three parts remain?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

