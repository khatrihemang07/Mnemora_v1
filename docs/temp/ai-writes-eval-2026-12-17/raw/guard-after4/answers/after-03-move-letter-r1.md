# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.9 s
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

- ai_conversation create 01a28505-59f1-75a7-b4d8-6906171c9355 (source )
- ai_entry create 01a28505-59f2-71c9-b223-5345adfaf0bb (source )
- ai_conversation update 01a28505-59f1-75a7-b4d8-6906171c9355 (source )
- ai_entry create 01a28505-59f2-71c9-b223-5348ac5d1750 (source )
- ai_entry create 01a28505-6b85-72c7-ae43-6fde15931f53 (source )
- ai_entry create 01a28505-6b8b-73f4-8aa6-98cdf3db8820 (source )
- ai_entry create 01a28505-7edf-742f-a2c7-83774c4f1fa6 (source )
- ai_entry create 01a28505-7ee3-7618-8796-78e012fd9f20 (source )
- ai_entry create 01a28505-8c57-7187-ae9f-52bd70afd8bb (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" from Friday 18 Dec to Saturday 19 Dec 2026. It stays open in your Job hunt list [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

