# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 12.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a284ec-56aa-757a-b211-a0986cd3f729","due_date":"2026-12-19"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task update 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a284f4-4097-7699-a773-51abe4dc736b (source )
- ai_entry create 01a284f4-4098-7153-b676-3ccf36fc0560 (source )
- ai_conversation update 01a284f4-4097-7699-a773-51abe4dc736b (source )
- ai_entry create 01a284f4-4098-7153-b676-3cd20858e610 (source )
- ai_entry create 01a284f4-4c70-7174-9f5a-81d6b0178ba2 (source )
- ai_entry create 01a284f4-4c75-77a6-9018-8d1c137a788f (source )
- ai_entry create 01a284f4-5f5f-74fa-b73f-2003f0234e29 (source )
- ai_entry create 01a284f4-5f64-7502-be94-aeb10cb46784 (source )
- ai_entry create 01a284f4-7049-7074-8277-00736b56c313 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved **Write a cover letter template** (Job hunt) from Friday 18 Dec to **Saturday 19 Dec** [01a284ec-56aa-757a-b211-a0986cd3f729]. It is still open, with no time set.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

