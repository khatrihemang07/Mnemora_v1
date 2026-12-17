# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 13.8 s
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

- ai_conversation create 01a284f9-299c-74e0-ab6d-dcfa057968de (source )
- ai_entry create 01a284f9-299c-74e0-ab6d-dcfc9bed9dca (source )
- ai_conversation update 01a284f9-299c-74e0-ab6d-dcfa057968de (source )
- ai_entry create 01a284f9-299d-7396-b042-13f5ae59b64c (source )
- ai_entry create 01a284f9-3ada-7204-ad2d-7d2d0f23da6f (source )
- ai_entry create 01a284f9-3ae0-77ff-9cf3-ba2ec68e7378 (source )
- ai_entry create 01a284f9-5275-7351-bca6-ad816af13220 (source )
- ai_entry create 01a284f9-527a-7745-bc85-8ad2166bf323 (source )
- ai_entry create 01a284f9-5f85-747a-a704-d96afd36cc43 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" from Friday, 18 Dec to Saturday, 19 Dec in your Job hunt list. It is still open [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

