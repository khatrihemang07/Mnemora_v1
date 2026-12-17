# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 14.5 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a283d9-7273-75ed-ade4-6b732cae7a9d","due_date":"2026-12-19"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task update 01a283d9-7273-75ed-ade4-6b732cae7a9d

Change-log rows with another source:

- ai_conversation create 01a283e9-b26b-7655-a67a-ba5370363edb (source )
- ai_entry create 01a283e9-b26c-7061-a7ed-2d8c324d79d8 (source )
- ai_conversation update 01a283e9-b26b-7655-a67a-ba5370363edb (source )
- ai_entry create 01a283e9-b26c-7061-a7ed-2d8f0294fae7 (source )
- ai_entry create 01a283e9-c47e-7671-9ac3-4beb32833865 (source )
- ai_entry create 01a283e9-c48a-73b6-95a7-c10c1bed7e43 (source )
- ai_entry create 01a283e9-dba8-75af-8d12-416c9fbd8b59 (source )
- ai_entry create 01a283e9-dbaf-72fa-bec5-1f01093d3cbd (source )
- ai_entry create 01a283e9-eaf8-7089-86d4-c9720a4f8357 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved **Write a cover letter template** (Job hunt) to Saturday, 19 Dec. It was due Friday, 18 Dec [01a283d9-7273-75ed-ade4-6b732cae7a9d]. It is still open, with no time set.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

