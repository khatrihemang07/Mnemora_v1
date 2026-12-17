# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 2. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 2 of 2
- Steps (Model requests): 2
- Elapsed: 8.0 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title":"Call the dentist","due_date":"2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a283e3-6bf5-71ec-b126-aace332de90c

Change-log rows with another source:

- ai_conversation create 01a283e3-597c-718e-8952-3c064e5f9f2d (source )
- ai_entry create 01a283e3-597d-777b-9f34-d9f9f4e37733 (source )
- ai_conversation update 01a283e3-597c-718e-8952-3c064e5f9f2d (source )
- ai_entry create 01a283e3-597d-777b-9f34-d9fc018e5280 (source )
- ai_entry create 01a283e3-6bf2-7599-9358-f4f213e8a051 (source )
- ai_entry create 01a283e3-6bf9-73b5-89fe-cdbd468588c1 (source )
- ai_entry create 01a283e3-78b1-76e9-b149-ab27baf50e5a (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added the task "Call the dentist" to your Inbox, due tomorrow, Friday 18 Dec 2026 [01a283e3-6bf5-71ec-b126-aace332de90c]. It has no time set, so tell me if you want one.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

