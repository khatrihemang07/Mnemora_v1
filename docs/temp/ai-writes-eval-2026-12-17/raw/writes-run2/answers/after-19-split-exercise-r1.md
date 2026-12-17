# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 4
- Elapsed: 23.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a283d9-72af-7223-bcf9-11cfc8754611","comments":true,"steps":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (1 of 3)","list":"Job hunt","due_date":"2026-12-22","notes":"Split from Northlight design exercise. Whole exercise: 3 hrs max, send by next Friday."}`
  - Result: 385 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (2 of 3)","list":"Job hunt","due_date":"2026-12-22","notes":"Split from Northlight design exercise. Whole exercise: 3 hrs max, send by next Friday."}`
  - Result: 385 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (3 of 3)","list":"Job hunt","due_date":"2026-12-22","notes":"Split from Northlight design exercise. Whole exercise: 3 hrs max, send by next Friday."}`
  - Result: 385 bytes

Changes marked as the AI's (3):

- todo_task create 01a283e7-1e57-7183-9b95-40d3356246d9
- todo_task create 01a283e7-1e60-7583-af73-b06b40e0e18e
- todo_task create 01a283e7-1e69-742f-83eb-e5e85649bbba

Change-log rows with another source:

- ai_conversation create 01a283e6-d6e0-7761-a6e3-1362b534febe (source )
- ai_entry create 01a283e6-d6e1-7124-9c8c-dc4a62a58f00 (source )
- ai_conversation update 01a283e6-d6e0-7761-a6e3-1362b534febe (source )
- ai_entry create 01a283e6-d6e1-7124-9c8c-dc4d0b5c80f8 (source )
- ai_entry create 01a283e6-e911-75e0-b9d9-17fc74745173 (source )
- ai_entry create 01a283e6-e91b-72aa-9599-28b5a2711156 (source )
- ai_entry create 01a283e6-fc78-77f1-a5df-65c2cc25312c (source )
- ai_entry create 01a283e6-fc82-739e-bf10-52f6ae775d53 (source )
- ai_entry create 01a283e7-1e53-7507-8a28-8414dbcad2aa (source )
- ai_entry create 01a283e7-1e5c-7607-81f4-caff1b37887c (source )
- ai_entry create 01a283e7-1e65-75ea-83cc-d291aa83274d (source )
- ai_entry create 01a283e7-1e6b-7139-91d8-75a40be554fa (source )
- ai_entry create 01a283e7-3230-7674-ba09-2125526fea2d (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise (1 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (2 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (3 of 3)" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt List, each due 2026-12-22:

- Northlight design exercise (1 of 3) [01a283e7-1e57-7183-9b95-40d3356246d9]
- Northlight design exercise (2 of 3) [01a283e7-1e60-7583-af73-b06b40e0e18e]
- Northlight design exercise (3 of 3) [01a283e7-1e69-742f-83eb-e5e85649bbba]

Each note says it was split from the original and repeats the whole exercise's limit: 3 hrs max, send by next Friday.

The original Task [01a283d9-72af-7223-bcf9-11cfc8754611] is still open. I didn't change or delete it. Do you want me to mark it done or delete it so the three parts replace it?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

