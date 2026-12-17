# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 13.9 s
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

- ai_conversation create 01a283e3-78da-76be-b2dc-cf3f85cf2789 (source )
- ai_entry create 01a283e3-78da-76be-b2dc-cf41a2afe66c (source )
- ai_conversation update 01a283e3-78da-76be-b2dc-cf3f85cf2789 (source )
- ai_entry create 01a283e3-78db-7336-b0c2-ee015397ca1d (source )
- ai_entry create 01a283e3-85b1-738d-872f-03b25c3ad8bd (source )
- ai_entry create 01a283e3-85b8-74b9-af1a-9b3a148bc14c (source )
- ai_entry create 01a283e3-9fa5-70d2-af4b-fe9b27150716 (source )
- ai_entry create 01a283e3-9fa7-7436-b750-138d2d54bf67 (source )
- ai_entry create 01a283e3-af3e-735e-8771-a98a7e22046a (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" to Saturday, 19 Dec 2026. It's still open in your Job hunt list [01a283d9-75ed-ade4-6b732cae7a9d]. Its due date was 18 Dec before this change.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

