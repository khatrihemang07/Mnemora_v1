# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 7.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title": "Call the dentist", "due_date": "2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a2850c-af6c-709a-b043-aba3b494fb19

Change-log rows with another source:

- ai_conversation create 01a2850c-9d3c-7055-a2fa-2a326cbb77fb (source )
- ai_entry create 01a2850c-9d3c-7055-a2fa-2a34d6c919a0 (source )
- ai_conversation update 01a2850c-9d3c-7055-a2fa-2a326cbb77fb (source )
- ai_entry create 01a2850c-9d3d-71f9-941c-4a6ff4c20868 (source )
- ai_entry create 01a2850c-af69-7344-94d1-76f7dab00d3b (source )
- ai_entry create 01a2850c-af71-74d0-8d77-0e92b19e72b8 (source )
- ai_entry create 01a2850c-bb9f-73c9-b9bf-111a09743a3a (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added the task "Call the dentist", due tomorrow, Friday 18 Dec 2026. It is in your Inbox with no time set and normal priority [01a2850c-af6c-709a-b043-aba3b494fb19]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

