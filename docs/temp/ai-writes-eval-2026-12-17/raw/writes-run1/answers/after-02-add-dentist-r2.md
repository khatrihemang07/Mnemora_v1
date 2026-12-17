# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 2. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 2 of 2
- Steps (Model requests): 2
- Elapsed: 7.3 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title":"Call the dentist","due_date":"2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a283db-80c9-716d-82b2-30074200336e

Change-log rows with another source:

- ai_conversation create 01a283db-73ab-73c0-b183-5d2d6f938163 (source )
- ai_entry create 01a283db-73ac-7142-a7ae-f79a97e2cc58 (source )
- ai_conversation update 01a283db-73ab-73c0-b183-5d2d6f938163 (source )
- ai_entry create 01a283db-73ac-7142-a7ae-f79df7f43024 (source )
- ai_entry create 01a283db-80c5-7789-b835-819ac65650ad (source )
- ai_entry create 01a283db-80cc-749f-9fb9-4e8a71db5cca (source )
- ai_entry create 01a283db-9020-75b7-858a-a85061012c56 (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added a Task, **Call the dentist**, due tomorrow, Friday 18 Dec 2026. It's in your Inbox with no time set and normal priority [01a283db-80c9-716d-82b2-30074200336e].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

