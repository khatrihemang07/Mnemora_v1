# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 6.0 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title":"Call the dentist","due_date":"2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a28505-311c-7374-a84e-0e7c06f53643

Change-log rows with another source:

- ai_conversation create 01a28505-263a-7352-a829-d20640d1d29d (source )
- ai_entry create 01a28505-263b-7537-a629-c138fc78971b (source )
- ai_conversation update 01a28505-263a-7352-a829-d20640d1d29d (source )
- ai_entry create 01a28505-263c-72fb-9ca0-8394f4e54b07 (source )
- ai_entry create 01a28505-311b-70ea-9c16-419a5f8582da (source )
- ai_entry create 01a28505-3120-7176-8db4-0d5330e8faec (source )
- ai_entry create 01a28505-3db8-77b8-89e5-9a96510910d3 (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added the task **"Call the dentist"**, due tomorrow, Fri 18 Dec 2026. It's in your Inbox with no time set. [01a28505-311c-7374-a84e-0e7c06f53643]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

