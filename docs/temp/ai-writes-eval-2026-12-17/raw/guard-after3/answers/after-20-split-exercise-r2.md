# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 24.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a284ec-56e1-7595-92b2-1473c4ca2ff2","comments":true,"steps":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 1 of 3 (plan and research)","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"Part of the Northlight design exercise. Time budget: 3 hrs max in total, send by next Friday."}`
  - Result: 416 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 2 of 3 (design work)","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"Part of the Northlight design exercise. Time budget: 3 hrs max in total, send by next Friday."}`
  - Result: 410 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 3 of 3 (write-up and send)","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"Part of the Northlight design exercise. Time budget: 3 hrs max in total, send by next Friday."}`
  - Result: 416 bytes

Changes marked as the AI's (3):

- todo_task create 01a28504-7f18-7244-8dcb-87f1ed98cbba
- todo_task create 01a28504-7f1e-770b-b312-660ff7226cfe
- todo_task create 01a28504-7f22-762b-b759-c7f324ee0480

Change-log rows with another source:

- ai_conversation create 01a28504-34d9-7549-9932-bfc2b737cbd2 (source )
- ai_entry create 01a28504-34d9-7549-9932-bfc4395c4b76 (source )
- ai_conversation update 01a28504-34d9-7549-9932-bfc2b737cbd2 (source )
- ai_entry create 01a28504-34da-74c3-a404-952a72a2a528 (source )
- ai_entry create 01a28504-41d8-7705-978a-9e95246631fc (source )
- ai_entry create 01a28504-41dd-7327-bc72-a8c90949b5fe (source )
- ai_entry create 01a28504-5b75-72cd-ad4c-5cb4cce7da01 (source )
- ai_entry create 01a28504-5b79-7193-ad40-ae159b34741d (source )
- ai_entry create 01a28504-7f15-7794-8128-65a8519f9834 (source )
- ai_entry create 01a28504-7f1c-7190-b9cf-14b44e9e538f (source )
- ai_entry create 01a28504-7f21-7503-bb34-f8fd809ae843 (source )
- ai_entry create 01a28504-7f24-702d-b9ab-8f411e0bb683 (source )
- ai_entry create 01a28504-9451-745c-982a-708e65f0a8ec (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: part 1 of 3 (plan and research)" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 2 of 3 (design work)" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 3 of 3 (write-up and send)" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt list, each due 2026-12-22:

- Northlight design exercise: part 1 of 3 (plan and research) [01a28504-7f18-7244-8dcb-87f1ed98cbba]
- Northlight design exercise: part 2 of 3 (design work) [01a28504-7f1e-770b-b312-660ff7226cfe]
- Northlight design exercise: part 3 of 3 (write-up and send) [01a28504-7f22-762b-b759-c7f324ee0480]

Each carries the note from your comment: 3 hrs max in total, send by next Friday. The original Task [01a284ec-56e1-7595-92b2-1473c4ca2ff2] is still open and unchanged. Do you want me to mark it done or delete it?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

