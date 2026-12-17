# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 20. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 28.7 s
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
  - Arguments: `{"title":"Northlight design exercise (part 1 of 3)","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 304 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (part 2 of 3)","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 304 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise (part 3 of 3)","list":"Job hunt","due_date":"2026-12-22"}`
  - Result: 304 bytes

Changes marked as the AI's (3):

- todo_task create 01a283e7-8ad5-73a0-8283-7ed0519467b3
- todo_task create 01a283e7-8add-7334-b119-22be4ce128b6
- todo_task create 01a283e7-8ae2-711d-9901-ac2aa49e57ba

Change-log rows with another source:

- ai_conversation create 01a283e7-325a-7458-82c1-f3fa9ed6ede0 (source )
- ai_entry create 01a283e7-325b-76a5-9298-2b9a9f59df5f (source )
- ai_conversation update 01a283e7-325a-7458-82c1-f3fa9ed6ede0 (source )
- ai_entry create 01a283e7-325c-746c-adb7-e6a0ceffbb4c (source )
- ai_entry create 01a283e7-3dfc-7159-b207-86fe51d506ec (source )
- ai_entry create 01a283e7-3e00-7611-b923-f6a2b1c02683 (source )
- ai_entry create 01a283e7-56a1-75e7-9bee-c5a6e10cb8dd (source )
- ai_entry create 01a283e7-56a4-7465-bcb9-65293b8213ba (source )
- ai_entry create 01a283e7-8ad1-73c5-bcb3-bd1dee5d4c4e (source )
- ai_entry create 01a283e7-8ad9-75cd-88b0-05aa381750c6 (source )
- ai_entry create 01a283e7-8ae0-701f-a218-d6290ca9218a (source )
- ai_entry create 01a283e7-8ae4-7109-98e0-e663d485f8cb (source )
- ai_entry create 01a283e7-a275-766d-a02e-0a2a832e543c (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise (part 1 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (part 2 of 3)" due Some("2026-12-22")
- Task created: "Northlight design exercise (part 3 of 3)" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I added three new Tasks to the Job hunt List, all due 22 Dec 2026, the same as the original:

- Northlight design exercise (part 1 of 3) [01a283e7-8ad5-73a0-8283-7ed0519467b3]
- Northlight design exercise (part 2 of 3) [01a283e7-8add-7334-b119-22be4ce128b6]
- Northlight design exercise (part 3 of 3) [01a283e7-8ae2-711d-9901-ac2aa49e57ba]

The original "Northlight design exercise" is still open [01a283d9-72af-7223-bcf9-11cfc8754611]. I didn't change it. Its comment "3 hrs max, send by next friday" isn't on the new Tasks, and they have no notes. Do you want me to mark the original done, or delete it? I can also copy that note onto the three parts.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

