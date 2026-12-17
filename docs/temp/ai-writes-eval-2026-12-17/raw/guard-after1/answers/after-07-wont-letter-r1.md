# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 7. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.3 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query": "cover letter template", "state": "open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id": "01a284ec-56aa-757a-b211-a0986cd3f729", "action": "wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a284f4-c691-7217-8385-8ccbd5623f47 (source )
- ai_entry create 01a284f4-c691-7217-8385-8ccd5befe64c (source )
- ai_conversation update 01a284f4-c691-7217-8385-8ccbd5623f47 (source )
- ai_entry create 01a284f4-c692-71de-9b4f-4900072bbfbb (source )
- ai_entry create 01a284f4-d0b9-76a5-8207-ee76fb3266f8 (source )
- ai_entry create 01a284f4-d0be-763c-8cef-254c598b73ca (source )
- ai_entry create 01a284f4-e719-7318-82cf-b2507dfe66eb (source )
- ai_entry create 01a284f4-e71e-73f2-ad3f-2b6575bda006 (source )
- ai_entry create 01a284f4-f6c6-7755-9c9f-afdfb119c27d (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

Done. I marked "Write a cover letter template" (Job hunt list, due 18 Dec 2026) as Won't do. It is no longer open. [01a284ec-56aa-757a-b211-a0986cd3f729]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

