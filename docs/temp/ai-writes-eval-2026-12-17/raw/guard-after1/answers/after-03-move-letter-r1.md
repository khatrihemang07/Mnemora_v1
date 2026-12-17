# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.8 s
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

- ai_conversation create 01a284f4-0e8c-7064-b29e-3d5193b6280f (source )
- ai_entry create 01a284f4-0e8c-7064-b29e-3d535c73a65d (source )
- ai_conversation update 01a284f4-0e8c-7064-b29e-3d5193b6280f (source )
- ai_entry create 01a284f4-0e8d-7076-a279-336a5fecebe7 (source )
- ai_entry create 01a284f4-1db7-75ab-b1b9-f1b075bebef8 (source )
- ai_entry create 01a284f4-1dbc-757a-a92d-8f69fdfa5a2c (source )
- ai_entry create 01a284f4-32d5-72f1-be48-4eb56ddbbd2a (source )
- ai_entry create 01a284f4-32d8-7590-909c-1c7bd58af126 (source )
- ai_entry create 01a284f4-4082-7538-9a9a-e8823690817f (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" from Friday 18 Dec to Saturday 19 Dec in your Job hunt list [01a284ec-56aa-757a-b211-a0986cd3f729]. It is still open.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

