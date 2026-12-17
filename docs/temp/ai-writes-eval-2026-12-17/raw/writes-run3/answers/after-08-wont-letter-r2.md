# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 13.3 s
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

- ai_conversation create 01a283ea-bbd2-740f-8c00-7a89d1b4fb34 (source )
- ai_entry create 01a283ea-bbd3-700a-8d7b-93d903c2cec0 (source )
- ai_conversation update 01a283ea-bbd2-740f-8c00-7a89d1b4fb34 (source )
- ai_entry create 01a283ea-bbd3-700a-8d7b-93dc88678785 (source )
- ai_entry create 01a283ea-c87c-7389-a33c-01c3a2713faa (source )
- ai_entry create 01a283ea-c886-73d0-91d0-43ae3c6fb25c (source )
- ai_entry create 01a283ea-e069-75b0-b264-12bbc7434230 (source )
- ai_entry create 01a283ea-e072-70b0-b904-721257447a78 (source )
- ai_entry create 01a283ea-ef9f-74a8-a09b-5e7444e90767 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked "Write a cover letter template" (Job hunt list, due 2026-12-18) as Won't do. It is no longer open. [01a283d9-7273-75ed-ade4-6b732cae7a9d]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

