# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 5
- Elapsed: 33.9 s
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
  - Arguments: `{"title":"Northlight design exercise: part 1 of 3","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 303 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 2 of 3","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 303 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 3 of 3","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 303 bytes

Changes marked as the AI's (3):

- todo_task create 01a284f8-65ce-727c-81d5-ae91c97c7d58
- todo_task create 01a284f8-65d2-7463-8519-b55abb59e7af
- todo_task create 01a284f8-65d4-7567-bcd9-53e8beceb9e4

Change-log rows with another source:

- ai_conversation create 01a284f7-fa62-775a-9935-aa6a909e65a1 (source )
- ai_entry create 01a284f7-fa63-7572-8980-fe0174f07683 (source )
- ai_conversation update 01a284f7-fa62-775a-9935-aa6a909e65a1 (source )
- ai_entry create 01a284f7-fa64-73f1-b852-6dca50923e3b (source )
- ai_entry create 01a284f8-119f-7058-802d-02bddd517e42 (source )
- ai_entry create 01a284f8-11a3-752a-b9cd-d418894d26db (source )
- ai_entry create 01a284f8-2581-71b5-acc9-040557a59239 (source )
- ai_entry create 01a284f8-2585-7768-aed5-c5e1aac53197 (source )
- ai_entry create 01a284f8-4e14-716a-ba50-2575f633dbb3 (source )
- ai_entry create 01a284f8-65cb-7054-9c0f-4cfa6632f20a (source )
- ai_entry create 01a284f8-65d1-7289-81e8-8a57166da908 (source )
- ai_entry create 01a284f8-65d3-75a1-87fe-10e84b299f95 (source )
- ai_entry create 01a284f8-65d5-762d-bda2-c050009b239f (source )
- ai_entry create 01a284f8-7ead-72e2-8f1d-b52dc6fc0238 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: part 1 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 2 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 3 of 3" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I've created the three smaller Tasks in Job hunt, each due 22 Dec:

- Northlight design exercise: part 1 of 3 [01a284f8-65ce-727c-81d5-ae91c97c7d58]
- Northlight design exercise: part 2 of 3 [01a284f8-65d2-7463-8519-b55abb59e7af]
- Northlight design exercise: part 3 of 3 [01a284f8-65d4-7567-bcd9-53e8beceb9e4]

The original "Northlight design exercise" [01a284ec-56e1-7595-92b2-1473c4ca2ff2] is still open and unchanged. The new Tasks have no notes and no link to it, apart from the matching titles. My earlier reply said the tool was unavailable; that was wrong, and this time the tool worked.

Do you want me to close the original, or add your "3 hrs max, send by next friday" note to the new Tasks?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

