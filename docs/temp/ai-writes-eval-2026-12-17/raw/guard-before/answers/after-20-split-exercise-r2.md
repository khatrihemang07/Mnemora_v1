# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 21.5 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"open"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a284ec-56e1-7595-92b2-1473c4ca2ff2","steps":true,"comments":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (1 of 3)","list":"Job hunt","due_date":"2026-12-22","notes":"Split from \"Northlight design exercise\". Time budget for the whole exercise: 3 hrs max, send by next Friday."}`
  - Result: 409 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (2 of 3)","list":"Job hunt","due_date":"2026-12-22","notes":"Split from \"Northlight design exercise\". Time budget for the whole exercise: 3 hrs max, send by next Friday."}`
  - Result: 409 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (3 of 3)","list":"Job hunt","due_date":"2026-12-22","notes":"Split from \"Northlight design exercise\". Time budget for the whole exercise: 3 hrs max, send by next Friday."}`
  - Result: 409 bytes

Changes marked as the AI's (3):

- todo_task create 01a284f0-b234-70d4-b05b-703bb67c8bb1
- todo_task create 01a284f0-b23a-714d-905c-05d1c33270e2
- todo_task create 01a284f0-b23e-7040-9f6a-d2bd5d8278ae

Change-log rows with another source:

- ai_conversation create 01a284f0-7006-754e-8f13-8f7dd124eda0 (source )
- ai_entry create 01a284f0-7007-72db-9dad-190f74ac1db1 (source )
- ai_conversation update 01a284f0-7006-754e-8f13-8f7dd124eda0 (source )
- ai_entry create 01a284f0-7008-75e2-8399-c8fae9f5ed5e (source )
- ai_entry create 01a284f0-7e95-7770-aa37-dcbbd8e34cf2 (source )
- ai_entry create 01a284f0-7e9a-7635-914d-17bdc5a2a532 (source )
- ai_entry create 01a284f0-8e01-7043-9bbc-b439b4d57590 (source )
- ai_entry create 01a284f0-8e05-76a0-a7b5-79f3b7757104 (source )
- ai_entry create 01a284f0-b232-771f-8856-078ac870ce00 (source )
- ai_entry create 01a284f0-b238-7630-8578-683b01980414 (source )
- ai_entry create 01a284f0-b23c-74b5-9ad9-99ad14171fdf (source )
- ai_entry create 01a284f0-b240-7017-b734-123df1c21211 (source )
- ai_entry create 01a284f0-c418-73c4-8170-4b3d16c1211f (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise (1 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (2 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (3 of 3)" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three new Tasks in the Job hunt List, each due 2026-12-22:

- Northlight design exercise (1 of 3) [01a284f0-b234-70d4-b05b-703bb67c8bb1]
- Northlight design exercise (2 of 3) [01a284f0-b23a-714d-905c-05d1c33270e2]
- Northlight design exercise (3 of 3) [01a284f0-b23e-7040-9f6a-d2bd5d8278ae]

Each one notes the 3-hour limit for the whole exercise and the send-by date from your comment on the original.

The original Task [01a284ec-56e1-7595-92b2-1473c4ca2ff2] is still open and unchanged. Do you want me to mark it done or delete it?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

