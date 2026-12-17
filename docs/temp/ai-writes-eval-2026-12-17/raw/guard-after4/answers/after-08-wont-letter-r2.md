# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 11.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a284ec-56aa-757a-b211-a0986cd3f729","action":"wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a28506-55aa-7065-ba4d-0a517fb8406d (source )
- ai_entry create 01a28506-55aa-7065-ba4d-0a536ed9ee75 (source )
- ai_conversation update 01a28506-55aa-7065-ba4d-0a517fb8406d (source )
- ai_entry create 01a28506-55ab-72c4-ae7e-8215b5e60b4b (source )
- ai_entry create 01a28506-6080-7452-8c40-07c07323642c (source )
- ai_entry create 01a28506-6086-76fc-a6ae-94dd8f51c5b9 (source )
- ai_entry create 01a28506-758d-755e-a808-2da76cf228c2 (source )
- ai_entry create 01a28506-7592-7251-be6d-f9ce8ee165eb (source )
- ai_entry create 01a28506-83ea-7055-9faa-ac73e08e02a3 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked "Write a cover letter template" (Job hunt list, due 2026-12-18) as Won't do. It is no longer open. [01a284ec-56aa-757a-b211-a0986cd3f729]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

