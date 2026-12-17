# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 4
- Elapsed: 23.7 s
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
  - Arguments: `{"title":"Northlight design exercise – part 1 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Split from [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. Budget: 3 hrs max in total, send by next Friday."}`
  - Result: 405 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise – part 2 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Split from [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. Budget: 3 hrs max in total, send by next Friday."}`
  - Result: 405 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise – part 3 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Split from [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. Budget: 3 hrs max in total, send by next Friday."}`
  - Result: 405 bytes

Changes marked as the AI's (3):

- todo_task create 01a28510-d7d9-7663-8f8b-f345c3ece393
- todo_task create 01a28510-d7df-70bd-889f-4f21d66cda55
- todo_task create 01a28510-d7e4-7042-b336-01a29a05fc00

Change-log rows with another source:

- ai_conversation create 01a28510-92ea-72a3-8046-b87512097276 (source )
- ai_entry create 01a28510-92ea-72a3-8046-b877776fc322 (source )
- ai_conversation update 01a28510-92ea-72a3-8046-b87512097276 (source )
- ai_entry create 01a28510-92eb-7292-a703-b704350f4153 (source )
- ai_entry create 01a28510-a839-739f-add3-953a32887fcf (source )
- ai_entry create 01a28510-a83e-770a-92f5-fe345f3472b1 (source )
- ai_entry create 01a28510-bb12-777c-9d8c-31697ff2532e (source )
- ai_entry create 01a28510-bb16-72c8-be9c-dbf65c52b15b (source )
- ai_entry create 01a28510-d7d6-771c-85be-49ad7f5b17ff (source )
- ai_entry create 01a28510-d7de-7286-9d78-efe5f3b82e67 (source )
- ai_entry create 01a28510-d7e3-7761-b19d-c220830a7328 (source )
- ai_entry create 01a28510-d7e6-7693-b8bf-81e758fb11db (source )
- ai_entry create 01a28510-efa8-72c0-9aeb-6043f15aa635 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise – part 1 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise – part 2 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise – part 3 of 3" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt List, each due 22 Dec:

- Northlight design exercise – part 1 of 3 [01a28510-d7d9-7663-8f8b-f345c3ece393]
- Northlight design exercise – part 2 of 3 [01a28510-d7df-70bd-889f-4f21d66cda55]
- Northlight design exercise – part 3 of 3 [01a28510-d7e4-7042-b336-01a29a05fc00]

Each one notes the original and carries your limit: 3 hrs max in total, send by next Friday. The original Task [01a284ec-56e1-7595-92b2-1473c4ca2ff2] is still open and unchanged. Its notes were empty, so the three parts are separated by title only, with no specific scope for each. Do you want me to mark the original done, or leave it open?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

