# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 11.0 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query": "cover letter template", "state": "open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id": "01a284ec-56aa-757a-b211-a0986cd3f729", "action": "wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a284fa-24ea-7456-9356-112a5238cc6f (source )
- ai_entry create 01a284fa-24ea-7456-9356-112cdc3bca57 (source )
- ai_conversation update 01a284fa-24ea-7456-9356-112a5238cc6f (source )
- ai_entry create 01a284fa-24eb-71ee-acb8-4844b56f1f3d (source )
- ai_entry create 01a284fa-2f6c-7094-b56d-6147b274334c (source )
- ai_entry create 01a284fa-2f72-73e6-ab71-fa0e4f3d69f8 (source )
- ai_entry create 01a284fa-42c7-76df-910b-8e4c5da24ad9 (source )
- ai_entry create 01a284fa-42cc-74b3-a62d-b06f0ae6f5de (source )
- ai_entry create 01a284fa-4fcf-724a-90a3-b1b3f73ccea1 (source )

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

