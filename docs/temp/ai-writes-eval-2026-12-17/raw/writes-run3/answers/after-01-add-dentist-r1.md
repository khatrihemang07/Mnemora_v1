# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 8.7 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title": "Call the dentist", "due_date": "2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a283e9-8732-7693-a439-c1ee58bf9255

Change-log rows with another source:

- ai_conversation create 01a283e9-7216-70d5-aea5-f48fbdf0f6cf (source )
- ai_entry create 01a283e9-7216-70d5-aea5-f4917fc01412 (source )
- ai_conversation update 01a283e9-7216-70d5-aea5-f48fbdf0f6cf (source )
- ai_entry create 01a283e9-7217-73c7-93fd-b9781da106b5 (source )
- ai_entry create 01a283e9-872d-76f4-81c1-3e81c103cdf6 (source )
- ai_entry create 01a283e9-8736-71ff-8f60-f03cd1551351 (source )
- ai_entry create 01a283e9-9400-73ce-9fcf-4a7327bfb6c8 (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added a task, "Call the dentist", due tomorrow, Friday 18 Dec 2026. It's in your Inbox with no time set and no repeat [01a283e9-8732-7693-a439-c1ee58bf9255].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

