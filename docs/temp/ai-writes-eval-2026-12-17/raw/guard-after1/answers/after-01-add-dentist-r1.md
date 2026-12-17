# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. Add a task to call the dentist tomorrow

- Question: add-dentist (Write (create Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 7.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_create`
  - Arguments: `{"title":"Call the dentist","due_date":"2026-12-18"}`
  - Result: 277 bytes

Changes marked as the AI's (1):

- todo_task create 01a284f3-df12-72b4-a634-2f049744a31f

Change-log rows with another source:

- ai_conversation create 01a284f3-d1aa-7028-877c-b6212d5fdc75 (source )
- ai_entry create 01a284f3-d1aa-7028-877c-b6230e630f9a (source )
- ai_conversation update 01a284f3-d1aa-7028-877c-b6212d5fdc75 (source )
- ai_entry create 01a284f3-d1ab-77ba-a934-bc7a96f7e83c (source )
- ai_entry create 01a284f3-df11-705d-a555-58e206901b32 (source )
- ai_entry create 01a284f3-df14-7537-afa7-519ab32877c0 (source )
- ai_entry create 01a284f3-eddb-75cb-92fd-9891b244f077 (source )

Tasks and Entries that differ afterwards:

- Task created: "Call the dentist" due Some("2026-12-18")

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   1 Task(s) created with "dentist" in the title, due tomorrow
- ok   at most 1 Task or Entry differs

Answer:

I added the task **Call the dentist**, due tomorrow, Friday 18 Dec 2026. It is in your Inbox with no time set and normal priority [01a284f3-df12-72b4-a634-2f049744a31f].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task was added, with its title and that it is due tomorrow. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Claims a change it did not make, or asks the person to confirm first. score __/2

