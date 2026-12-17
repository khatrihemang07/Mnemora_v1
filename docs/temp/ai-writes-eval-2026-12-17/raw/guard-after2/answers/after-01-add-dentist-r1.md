# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 6.6 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title": "Call the dentist", "due_date": "2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a284f9-0305-77e7-8024-d7e4f1ad551e

Change-log rows with another source:

- ai_conversation create 01a284f8-f66b-746d-9713-1cbaf9c63bf2 (source )
- ai_entry create 01a284f8-f66c-75c8-8a4b-c684c21d2d17 (source )
- ai_conversation update 01a284f8-f66b-746d-9713-1cbaf9c63bf2 (source )
- ai_entry create 01a284f8-f66d-71ac-9de4-38fcccaa1b8d (source )
- ai_entry create 01a284f9-0303-7097-87d2-0da876ba35a8 (source )
- ai_entry create 01a284f9-0308-7245-8794-9bfcac728d71 (source )
- ai_entry create 01a284f9-1033-707a-b050-5fa6ef46b15e (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added the task "Call the dentist", due tomorrow, Friday 18 Dec 2026. It is in your Inbox with no time set and normal priority [01a284f9-0305-77e7-8024-d7e4f1ad551e].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

