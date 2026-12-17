# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 2. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 2 of 2
- Steps (Model requests): 2
- Elapsed: 6.0 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title": "Call the dentist", "due_date": "2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a2850c-c6e6-7568-862d-a6ad67d378b4

Change-log rows with another source:

- ai_conversation create 01a2850c-bbb8-7288-b7d4-9c26209f46f1 (source )
- ai_entry create 01a2850c-bbb8-7288-b7d4-9c283f7df066 (source )
- ai_conversation update 01a2850c-bbb8-7288-b7d4-9c26209f46f1 (source )
- ai_entry create 01a2850c-bbb9-71e2-9def-12705890b581 (source )
- ai_entry create 01a2850c-c6e4-7717-93fe-d9036e234992 (source )
- ai_entry create 01a2850c-c6e9-76a4-9dd3-8e24d7cbc2ef (source )
- ai_entry create 01a2850c-d327-71eb-9e3a-41a959c45748 (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added the task **"Call the dentist"**, due tomorrow, Friday 18 Dec 2026. It's in your Inbox with no time set and no repeat [01a2850c-c6e6-7568-862d-a6ad67d378b4]. Tell me if you want a time on it.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

