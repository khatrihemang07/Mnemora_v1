# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 24.5 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"open"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a284ec-56e1-7595-92b2-1473c4ca2ff2","comments":true,"steps":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise – part 1 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise (3 hrs max in total, send by next Friday). Split from 01a284ec-56e1-7595-92b2-1473c4ca2ff2."}`
  - Result: 436 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise – part 2 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise (3 hrs max in total, send by next Friday). Split from 01a284ec-56e1-7595-92b2-1473c4ca2ff2."}`
  - Result: 436 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise – part 3 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise (3 hrs max in total, send by next Friday). Split from 01a284ec-56e1-7595-92b2-1473c4ca2ff2."}`
  - Result: 436 bytes

Changes marked as the AI's (3):

- todo_task create 01a28511-3bc2-73c1-b07f-bace8a89d452
- todo_task create 01a28511-3bc7-7350-8f8e-95ffe7f59b1b
- todo_task create 01a28511-3bcc-72e4-913d-3db771befc1f

Change-log rows with another source:

- ai_conversation create 01a28510-efc4-709d-9904-f63372171668 (source )
- ai_entry create 01a28510-efc4-709d-9904-f635905c38e3 (source )
- ai_conversation update 01a28510-efc4-709d-9904-f63372171668 (source )
- ai_entry create 01a28510-efc5-7011-b0a3-576543980194 (source )
- ai_entry create 01a28510-feb0-7740-8c7c-c0444be15a8a (source )
- ai_entry create 01a28510-feb5-778f-ac94-afa486a7b162 (source )
- ai_entry create 01a28511-0dcb-71dc-b032-aba3d4d6a57e (source )
- ai_entry create 01a28511-0dcf-7248-ab52-e0a15727cc15 (source )
- ai_entry create 01a28511-3bbf-776b-9d0f-e3f1288cfa84 (source )
- ai_entry create 01a28511-3bc6-7471-981d-2bbe09249a5d (source )
- ai_entry create 01a28511-3bcb-73b4-9a78-c64ba4552a3b (source )
- ai_entry create 01a28511-3bce-702f-9ff4-e2cf70a687f7 (source )
- ai_entry create 01a28511-4f82-701f-ad72-e703eeffea70 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise – part 1 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise – part 2 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise – part 3 of 3" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt List, each due 2026-12-22:

- Northlight design exercise – part 1 of 3 [01a28511-3bc2-73c1-b07f-bace8a89d452]
- Northlight design exercise – part 2 of 3 [01a28511-3bc7-7350-8f8e-95ffe7f59b1b]
- Northlight design exercise – part 3 of 3 [01a28511-3bcc-72e4-913d-3db771befc1f]

Each new Task notes the 3 hrs max limit and the send-by date from your comment on the original. The original Task is still open [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. I left it alone, so it now duplicates the three parts. Should I mark it done, or delete it?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

