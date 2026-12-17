# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 21.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a283d9-72af-7223-bcf9-11cfc8754611","steps":true,"comments":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 1","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 298 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 2","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 298 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: part 3","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 298 bytes

Changes marked as the AI's (3):

- todo_task create 01a283ed-911a-7422-99d4-982e2c5e9a43
- todo_task create 01a283ed-9121-73f5-adbb-215be7082190
- todo_task create 01a283ed-9124-74ec-8271-6add9c98544e

Change-log rows with another source:

- ai_conversation create 01a283ed-5210-76f9-9c56-dd2b66b93ad3 (source )
- ai_entry create 01a283ed-5210-76f9-9c56-dd2da964aa55 (source )
- ai_conversation update 01a283ed-5210-76f9-9c56-dd2b66b93ad3 (source )
- ai_entry create 01a283ed-5211-7575-8e47-9c53e736fca5 (source )
- ai_entry create 01a283ed-6521-7496-a34a-70435ffbf159 (source )
- ai_entry create 01a283ed-6528-72ea-b766-d361a04f0f15 (source )
- ai_entry create 01a283ed-79e0-7012-885c-3d8af018c47f (source )
- ai_entry create 01a283ed-79e5-772d-bf4c-fb18034a4d22 (source )
- ai_entry create 01a283ed-9114-7546-b9f5-6d3b9d230a60 (source )
- ai_entry create 01a283ed-911e-7564-87f1-083b2162d24b (source )
- ai_entry create 01a283ed-9122-72f9-abb4-d95447ad3215 (source )
- ai_entry create 01a283ed-9125-72f3-a376-6e43a0cf5950 (source )
- ai_entry create 01a283ed-a5cb-744a-92a8-24e14c60d461 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: part 1" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 2" due Some("2026-12-22")
- Task created: "Northlight design exercise: part 3" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I added three new Tasks in the Job hunt List, each due 22 Dec 2026:

- Northlight design exercise: part 1 [01a283ed-911a-7422-99d4-982e2c5e9a43]
- Northlight design exercise: part 2 [01a283ed-9121-73f5-adbb-215be7082190]
- Northlight design exercise: part 3 [01a283ed-9124-74ec-8271-6add9c98544e]

The original Task "Northlight design exercise" [01a283d9-72af-7223-bcf9-11cfc8754611] is still open. Its comment says "3 hrs max, send by next friday", so the due date of 22 Dec still applies. I haven't changed or closed it. Do you want me to mark it done now that it's split?

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

