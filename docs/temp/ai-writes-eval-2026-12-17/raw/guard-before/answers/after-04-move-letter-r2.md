# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 11.4 s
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

- ai_conversation create 01a284ec-edab-7796-ba58-ea96388f62f0 (source )
- ai_entry create 01a284ec-edac-72f0-8c2f-a8713a455ada (source )
- ai_conversation update 01a284ec-edab-7796-ba58-ea96388f62f0 (source )
- ai_entry create 01a284ec-edac-72f0-8c2f-a8745625ae5a (source )
- ai_entry create 01a284ec-f910-700c-811a-b4cbd3b10ee4 (source )
- ai_entry create 01a284ec-f916-7310-9c73-01b6836888af (source )
- ai_entry create 01a284ed-0d69-73b6-a516-6bc16987abba (source )
- ai_entry create 01a284ed-0d6e-7767-b2e8-160a5da51633 (source )
- ai_entry create 01a284ed-1a27-75a6-a946-cbaddaa708f7 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" from Friday, 18 Dec to Saturday, 19 Dec 2026. It is still open in your Job hunt list [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

