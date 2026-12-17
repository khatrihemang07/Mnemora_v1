# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 11.7 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a283d9-7273-75ed-ade4-6b732cae7a9d","action":"wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a283d9-7273-75ed-ade4-6b732cae7a9d

Change-log rows with another source:

- ai_conversation create 01a283dc-552a-73db-97fc-0b343015610f (source )
- ai_entry create 01a283dc-552b-71a6-ac19-57155af66759 (source )
- ai_conversation update 01a283dc-552a-73db-97fc-0b343015610f (source )
- ai_entry create 01a283dc-552b-71a6-ac19-5718c4aa3799 (source )
- ai_entry create 01a283dc-6051-73ff-b0fc-142e28a91dab (source )
- ai_entry create 01a283dc-6053-7285-b517-17b89140f3f9 (source )
- ai_entry create 01a283dc-735f-7222-a03a-0f39f493e4e9 (source )
- ai_entry create 01a283dc-7362-725e-b67f-6194ba5f2ef7 (source )
- ai_entry create 01a283dc-82c3-710f-bc50-f6f84ebfc8be (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked **Write a cover letter template** (Job hunt list, due 18 Dec 2026) as Won't do. It is no longer open [01a283d9-7273-75ed-ade4-6b732cae7a9d]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

