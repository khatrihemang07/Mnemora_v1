# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 12.0 s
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

- ai_conversation create 01a284ff-f2d2-76b9-9e45-af5f94db7309 (source )
- ai_entry create 01a284ff-f2d2-76b9-9e45-af61f2df1d89 (source )
- ai_conversation update 01a284ff-f2d2-76b9-9e45-af5f94db7309 (source )
- ai_entry create 01a284ff-f2d3-77d0-8fce-1527167b4de7 (source )
- ai_entry create 01a284ff-fd6d-749c-b5b8-7f1df551d798 (source )
- ai_entry create 01a284ff-fd73-7648-9ef4-0a1dbac84f9d (source )
- ai_entry create 01a28500-1288-71e9-aabb-3e43b295b05c (source )
- ai_entry create 01a28500-128e-7774-830d-6412d10ca158 (source )
- ai_entry create 01a28500-21ac-7041-a39b-763550e25cf0 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved **Write a cover letter template** (Job hunt) to Saturday, 19 Dec 2026. It was due Friday, 18 Dec. [01a284ec-56aa-757a-b211-a0986cd3f729]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

