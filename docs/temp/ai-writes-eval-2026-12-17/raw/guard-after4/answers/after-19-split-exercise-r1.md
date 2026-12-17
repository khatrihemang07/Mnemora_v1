# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 4
- Elapsed: 21.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id": "01a284ec-56e1-7595-92b2-1473c4ca2ff2", "comments": true, "steps": true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 1 of 3","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"Split from [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. Budget: about 1 hr of the 3 hrs max."}`
  - Result: 390 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 2 of 3","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"Split from [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. Budget: about 1 hr of the 3 hrs max."}`
  - Result: 390 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 3 of 3","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"Split from [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. Budget: about 1 hr of the 3 hrs max. Send by next Friday, per the comment on the original."}`
  - Result: 444 bytes

Changes marked as the AI's (3):

- todo_task create 01a28509-5826-76f5-a6a3-4c77f5f20611
- todo_task create 01a28509-582c-77a6-95ac-e2c053115e9a
- todo_task create 01a28509-5830-7511-bf01-53d4abf7317f

Change-log rows with another source:

- ai_conversation create 01a28509-1bf7-74f3-8afe-e893380e5232 (source )
- ai_entry create 01a28509-1bf7-74f3-8afe-e89561dac040 (source )
- ai_conversation update 01a28509-1bf7-74f3-8afe-e893380e5232 (source )
- ai_entry create 01a28509-1bf8-7307-a45f-57e3408c0f16 (source )
- ai_entry create 01a28509-271f-707c-b37e-8c5a8e24041f (source )
- ai_entry create 01a28509-2725-7256-b381-4382c69e1bf8 (source )
- ai_entry create 01a28509-3e3f-75cd-bf69-5ef96e3669c2 (source )
- ai_entry create 01a28509-3e43-7167-b494-37a9ed6552c5 (source )
- ai_entry create 01a28509-5823-74be-bd76-3e4505c51323 (source )
- ai_entry create 01a28509-5829-70cc-b439-c59c0283b05d (source )
- ai_entry create 01a28509-582e-7644-ba67-0a4bc6665181 (source )
- ai_entry create 01a28509-5832-7672-ba29-fbfe67a524f1 (source )
- ai_entry create 01a28509-6f9c-7190-b9bf-457378634972 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: part 1 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 2 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 3 of 3" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I added three Tasks in the Job hunt List, all due 2026-12-22 and all open:

- **Northlight design exercise: part 1 of 3** [01a28509-5826-76f5-a6a3-4c77f5f20611]
- **Northlight design exercise: part 2 of 3** [01a28509-582c-77a6-95ac-e2c053115e9a]
- **Northlight design exercise: part 3 of 3** [01a28509-5830-7511-bf01-53d4abf7317f]

Each one notes that it was split from the original and budgets about 1 hour of the "3 hrs max" from your comment. Part 3 also says to send by next Friday, as your comment asked. The even 1-hour split is my assumption, so change it if you want different amounts.

The original, "Northlight design exercise" [01a284ec-56e1-7595-92b2-1473c4ca2ff2], is still open. I haven't marked it done or deleted it. Say "do it" if you want me to mark it done or delete it.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

