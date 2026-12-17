# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 7. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query": "cover letter template", "state": "open", "limit": 10}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id": "01a283d9-7273-75ed-ade4-6b732cae7a9d", "action": "wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a283d9-7273-75ed-ade4-6b732cae7a9d

Change-log rows with another source:

- ai_conversation create 01a283ea-8b41-72f8-a73b-28365a54bfd9 (source )
- ai_entry create 01a283ea-8b41-72f8-a73b-28388f9b21e4 (source )
- ai_conversation update 01a283ea-8b41-72f8-a73b-28365a54bfd9 (source )
- ai_entry create 01a283ea-8b41-72f8-a73b-283bcf1ffbd6 (source )
- ai_entry create 01a283ea-96b2-7336-9b3d-6578e08a6c33 (source )
- ai_entry create 01a283ea-96b5-7103-8619-5eaa1d296d4a (source )
- ai_entry create 01a283ea-ac8c-7444-8730-f48a8c6f710b (source )
- ai_entry create 01a283ea-ac95-73b7-b7a8-4a8a85f368ec (source )
- ai_entry create 01a283ea-bba7-75a4-8ded-38b77ae506dc (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked "Write a cover letter template" (Job hunt list, due 18 Dec 2026) as Won't do. It is no longer open. [01a283d9-7273-75ed-ade4-6b732cae7a9d]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

