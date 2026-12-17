# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 6.9 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title":"Call the dentist","due_date":"2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a283e3-4c60-74c0-911f-acd88595e434

Change-log rows with another source:

- ai_conversation create 01a283e3-3e6f-745a-94a1-82a2c6b2d108 (source )
- ai_entry create 01a283e3-3e6f-745a-94a1-82a42e5cc3aa (source )
- ai_conversation update 01a283e3-3e6f-745a-94a1-82a2c6b2d108 (source )
- ai_entry create 01a283e3-3e70-7593-9a6e-26277e2007e3 (source )
- ai_entry create 01a283e3-4c5c-7601-827a-1fcac446f6eb (source )
- ai_entry create 01a283e3-4c64-779e-bebe-924f666b1a3d (source )
- ai_entry create 01a283e3-5956-7245-a3fc-0d1d9c31668f (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added a task, "Call the dentist", due tomorrow, Fri 18 Dec 2026. It is in your Inbox with no time set [01a283e3-4c60-74c0-911f-acd88595e434].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

