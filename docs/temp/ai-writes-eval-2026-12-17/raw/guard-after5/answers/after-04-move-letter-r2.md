# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 4
- Elapsed: 20.5 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Write a cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a284ec-56aa-757a-b211-a0986cd3f729","due_date":"2026-12-19"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task update 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a2850d-05b2-7774-a7b3-66f612556e38 (source )
- ai_entry create 01a2850d-05b2-7774-a7b3-66f8920b7757 (source )
- ai_conversation update 01a2850d-05b2-7774-a7b3-66f612556e38 (source )
- ai_entry create 01a2850d-05b3-73a8-ae57-07942469c939 (source )
- ai_entry create 01a2850d-1076-71c1-9a11-d4d33a66d82a (source )
- ai_entry create 01a2850d-107b-741f-bfdd-afbead58e0e6 (source )
- ai_entry create 01a2850d-29ce-732a-82cc-991080426694 (source )
- ai_entry create 01a2850d-418c-75d1-a2e7-5c3bd2c904f7 (source )
- ai_entry create 01a2850d-418f-7612-a252-e7ff19e21d3f (source )
- ai_entry create 01a2850d-55a1-73f9-b9d1-512c26bb743e (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" to Saturday 19 Dec. It is in your Job hunt List and still open [01a284ec-56aa-757a-b211-a0986cd3f729]. My earlier message said the move had failed; that was wrong, and this time the change went through.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

