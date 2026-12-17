# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 14.3 s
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

- ai_conversation create 01a2850d-ce61-77da-b025-8ffb925af025 (source )
- ai_entry create 01a2850d-ce62-70ba-9e29-fd4f1330fead (source )
- ai_conversation update 01a2850d-ce61-77da-b025-8ffb925af025 (source )
- ai_entry create 01a2850d-ce62-70ba-9e29-fd5228951355 (source )
- ai_entry create 01a2850d-d941-763d-b1ee-02d992e15c8d (source )
- ai_entry create 01a2850d-d947-7468-9ae8-0e1075754d2b (source )
- ai_entry create 01a2850d-f48a-74c6-ad3a-261853b951d6 (source )
- ai_entry create 01a2850d-f48f-77a6-b313-8cfc5777a5f1 (source )
- ai_entry create 01a2850e-064b-72d4-8f15-16a2b1294977 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I've marked "Write a cover letter template" as Won't do. It was in your Job hunt list, due 18 Dec, and it's no longer open [01a284ec-56aa-757a-b211-a0986cd3f729]. If you want it back, say so and I'll reopen it.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

