# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 7. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 15.1 s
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

- ai_conversation create 01a283e4-4088-70a1-af1f-5d1fc94339d3 (source )
- ai_entry create 01a283e4-4089-7438-9ca6-1a2aec7f2a31 (source )
- ai_conversation update 01a283e4-4088-70a1-af1f-5d1fc94339d3 (source )
- ai_entry create 01a283e4-4089-7438-9ca6-1a2d6e3b9aaa (source )
- ai_entry create 01a283e4-5272-75cc-8464-d30278e8f77a (source )
- ai_entry create 01a283e4-5275-75b3-9880-b31a74e8da94 (source )
- ai_entry create 01a283e4-6ca6-773a-aa36-3d074417128c (source )
- ai_entry create 01a283e4-6cac-70f1-bca0-6b73d61efd80 (source )
- ai_entry create 01a283e4-7ba8-7732-806a-589fb9743e7d (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked "Write a cover letter template" (Job hunt list, due 2026-12-18) as Won't do [01a283d9-7273-75ed-ade4-6b732cae7a9d]. It is no longer open. You can say "reopen" if you change your mind.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

