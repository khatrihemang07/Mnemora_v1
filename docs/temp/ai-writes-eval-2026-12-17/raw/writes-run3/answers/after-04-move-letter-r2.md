# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 15.7 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a283d9-7273-75ed-ade4-6b732cae7a9d","due_date":"2026-12-19"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task update 01a283d9-7273-75ed-ade4-6b732cae7a9d

Change-log rows with another source:

- ai_conversation create 01a283e9-eb1c-7104-bfd0-f0da035cd1de (source )
- ai_entry create 01a283e9-eb1d-7116-81c3-d797310d7854 (source )
- ai_conversation update 01a283e9-eb1c-7104-bfd0-f0da035cd1de (source )
- ai_entry create 01a283e9-eb1e-770f-aef5-c7b72e38f12c (source )
- ai_entry create 01a283ea-007c-74ec-830b-94eecf109ff5 (source )
- ai_entry create 01a283ea-007f-71e5-a8d1-af624eb70c20 (source )
- ai_entry create 01a283ea-1811-7612-aee4-582917c9541e (source )
- ai_entry create 01a283ea-1814-71c1-bf2f-671a67de5563 (source )
- ai_entry create 01a283ea-2897-72f0-8d3b-85bceaa1e482 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" from Friday 18 Dec to Saturday 19 Dec in your Job hunt list [01a283d9-7273-75ed-ade4-6b732cae7a9d]. It is still open.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

