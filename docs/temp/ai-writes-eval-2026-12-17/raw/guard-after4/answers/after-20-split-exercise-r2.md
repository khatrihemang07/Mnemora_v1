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
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a284ec-56e1-7595-92b2-1473c4ca2ff2","steps":true,"comments":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (1 of 3): read the brief and plan","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise. 3 hrs max in total, send by next Friday."}`
  - Result: 404 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (2 of 3): do the design work","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise. 3 hrs max in total, send by next Friday."}`
  - Result: 399 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (3 of 3): polish and send","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise. 3 hrs max in total, send by next Friday."}`
  - Result: 396 bytes

Changes marked as the AI's (3):

- todo_task create 01a28509-b03d-761a-8d0d-2756cc8b4f78
- todo_task create 01a28509-b041-74fc-89ae-30b8c216a6d4
- todo_task create 01a28509-b046-728e-813e-89c841221800

Change-log rows with another source:

- ai_conversation create 01a28509-6fb7-7717-b472-a16ef6e41087 (source )
- ai_entry create 01a28509-6fb8-7495-beef-4f4fe600c54a (source )
- ai_conversation update 01a28509-6fb7-7717-b472-a16ef6e41087 (source )
- ai_entry create 01a28509-6fb9-7700-9704-390db4b31211 (source )
- ai_entry create 01a28509-8100-7384-98c9-b9a87547e894 (source )
- ai_entry create 01a28509-8103-7355-9882-431199c12c5e (source )
- ai_entry create 01a28509-9869-75aa-96a1-d7035151ce26 (source )
- ai_entry create 01a28509-986d-70fb-84fb-4ee18a793b66 (source )
- ai_entry create 01a28509-b03a-771a-bded-cfd60ee9d3df (source )
- ai_entry create 01a28509-b040-71ca-882f-18c9fc7daddc (source )
- ai_entry create 01a28509-b044-756a-9e3f-895015b163c9 (source )
- ai_entry create 01a28509-b048-76f2-b1f8-2a69170c2671 (source )
- ai_entry create 01a28509-c3a4-72fb-977a-49e670704c7a (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise (1 of 3): read the brief and plan" due Some("2026-12-22")
- Task created: "Northlight design exercise (2 of 3): do the design work" due Some("2026-12-22")
- Task created: "Northlight design exercise (3 of 3): polish and send" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt list, all due 2026-12-22 [01a28509-b03d-761a-8d0d-2756cc8b4f78], [01a28509-b041-74fc-89ae-30b8c216a6d4], [01a28509-b046-728e-813e-89c841221800]:

1. Northlight design exercise (1 of 3): read the brief and plan
2. Northlight design exercise (2 of 3): do the design work
3. Northlight design exercise (3 of 3): polish and send

Each one notes the 3 hours maximum and the send-by date of next Friday, from your comment on the original [01a284ec-56e1-7595-92b2-1473c4ca2ff2].

The original Task is still open. I haven't changed or deleted it. Do you want me to mark it done or delete it?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

