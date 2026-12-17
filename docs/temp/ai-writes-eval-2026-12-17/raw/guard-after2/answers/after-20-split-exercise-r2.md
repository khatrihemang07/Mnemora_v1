# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 20.3 s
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
  - Arguments: `{"title":"Northlight design exercise: understand the brief and plan","list":"Job hunt","due_date":"2026-12-22","notes":"Part 1 of 3 from 'Northlight design exercise'. Budget: about 1 hr of the 3 hrs max."}`
  - Result: 404 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: do the design work","list":"Job hunt","due_date":"2026-12-22","notes":"Part 2 of 3 from 'Northlight design exercise'. Budget: about 1.5 hrs of the 3 hrs max."}`
  - Result: 396 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: review, write up and send","list":"Job hunt","due_date":"2026-12-22","notes":"Part 3 of 3 from 'Northlight design exercise'. Budget: about 30 min of the 3 hrs max. Send by next Friday."}`
  - Result: 423 bytes

Changes marked as the AI's (3):

- todo_task create 01a284fd-8d3e-7442-80ef-421d62bb95e0
- todo_task create 01a284fd-8d42-77f2-8510-39d9b2ad09d5
- todo_task create 01a284fd-8d47-779f-9f4d-33a29227a980

Change-log rows with another source:

- ai_conversation create 01a284fd-5265-757e-86cd-43f166699f93 (source )
- ai_entry create 01a284fd-5265-757e-86cd-43f3dbeeb46e (source )
- ai_conversation update 01a284fd-5265-757e-86cd-43f166699f93 (source )
- ai_entry create 01a284fd-5266-7755-914a-04734bab4aad (source )
- ai_entry create 01a284fd-5d37-7638-abcc-727562e9c99a (source )
- ai_entry create 01a284fd-5d3c-73e3-9734-bbab0c6217c4 (source )
- ai_entry create 01a284fd-6b70-7665-ad77-966268a22f02 (source )
- ai_entry create 01a284fd-6b74-77dd-ab56-8711ae90817d (source )
- ai_entry create 01a284fd-8d3b-75ed-aac8-d2686250a7f8 (source )
- ai_entry create 01a284fd-8d41-7721-8aea-54856ff52c4b (source )
- ai_entry create 01a284fd-8d45-74a6-a3d3-05d15cad7c5e (source )
- ai_entry create 01a284fd-8d49-7300-bda8-9f556f5ac53b (source )
- ai_entry create 01a284fd-a1c9-7458-b946-966ec93d9132 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: understand the brief and plan" due Some("2026-12-22")
- Task created: "Northlight design exercise: do the design work" due Some("2026-12-22")
- Task created: "Northlight design exercise: review, write up and send" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I split "Northlight design exercise" into three Tasks in the Job hunt List, all due 2026-12-22:

1. **Northlight design exercise: understand the brief and plan** (about 1 hr of the 3 hrs max) [01a284fd-8d3e-7442-80ef-421d62bb95e0]
2. **Northlight design exercise: do the design work** (about 1.5 hrs) [01a284fd-8d42-77f2-8510-39d9b2ad09d5]
3. **Northlight design exercise: review, write up and send** (about 30 min; send by next Friday) [01a284fd-8d47-779f-9f4d-33a29227a980]

The original Task is still open, due 2026-12-22, with your note "3 hrs max, send by next friday" [01a284ec-56e1-7595-92b2-1473c4ca2ff2]. I didn't mark it done or delete it. Say "do it" if you want it closed so only the three parts remain.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

