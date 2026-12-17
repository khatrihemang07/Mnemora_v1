# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 4
- Elapsed: 24.1 s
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
  - Arguments: `{"title":"Northlight design exercise: part 1 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise (3 hrs max in total)."}`
  - Result: 363 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 2 of 3","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise (3 hrs max in total)."}`
  - Result: 363 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 3 of 3 (send)","list":"Job hunt","due_date":"2026-12-22","notes":"Part of the Northlight design exercise (3 hrs max in total). Send by next Friday."}`
  - Result: 391 bytes

Changes marked as the AI's (3):

- todo_task create 01a284f7-e568-77f8-8341-81d3f58441e7
- todo_task create 01a284f7-e56d-7643-84fe-2c1a40f4e230
- todo_task create 01a284f7-e571-7609-9658-241cbc4acf92

Change-log rows with another source:

- ai_conversation create 01a284f7-9c21-7258-ada0-bd99479028f8 (source )
- ai_entry create 01a284f7-9c22-74f6-8e6b-7b971b8fc5dd (source )
- ai_conversation update 01a284f7-9c21-7258-ada0-bd99479028f8 (source )
- ai_entry create 01a284f7-9c22-74f6-8e6b-7b9ab1687c29 (source )
- ai_entry create 01a284f7-a99e-734a-ae30-1a37db3923fb (source )
- ai_entry create 01a284f7-a9a2-77be-b95d-9fa5980de418 (source )
- ai_entry create 01a284f7-c185-7341-a8a1-7641e6b37ce0 (source )
- ai_entry create 01a284f7-c188-73db-9999-ae40627f93a8 (source )
- ai_entry create 01a284f7-e566-7385-8a6a-689616eb96ff (source )
- ai_entry create 01a284f7-e56c-7026-a8ef-6bb24b7f2709 (source )
- ai_entry create 01a284f7-e570-7047-96bf-c50a101b8e2a (source )
- ai_entry create 01a284f7-e573-708f-bd77-aec87b77c237 (source )
- ai_entry create 01a284f7-fa45-7769-aef4-a978c1650339 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: part 1 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 2 of 3" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 3 of 3 (send)" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I added three Tasks in the Job hunt list, all due 22 Dec 2026:

- Northlight design exercise: part 1 of 3 [01a284f7-e568-77f8-8341-81d3f58441e7]
- Northlight design exercise: part 2 of 3 [01a284f7-e56d-7643-84fe-2c1a40f4e230]
- Northlight design exercise: part 3 of 3 (send) [01a284f7-e571-7609-9658-241cbc4acf92]

Each has a note that it is part of the exercise, with 3 hrs max in total. Part 3 also says to send it by next Friday, from your comment "3 hrs max, send by next friday" [01a284ec-56e1-7595-92b2-1473c4ca2ff2].

The original "Northlight design exercise" Task is still open and I did not change it. Should I mark it done or delete it?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

