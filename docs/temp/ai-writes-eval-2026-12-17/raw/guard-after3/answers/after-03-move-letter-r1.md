# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 13.5 s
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

- ai_conversation create 01a284ff-be28-7191-a801-726e7c81b74a (source )
- ai_entry create 01a284ff-be29-74d8-97d2-8da7588cfa2b (source )
- ai_conversation update 01a284ff-be28-7191-a801-726e7c81b74a (source )
- ai_entry create 01a284ff-be29-74d8-97d2-8daac1c55711 (source )
- ai_entry create 01a284ff-cbce-755f-abea-c77df889b4fa (source )
- ai_entry create 01a284ff-cbd4-7542-a767-e5ea32c10d3b (source )
- ai_entry create 01a284ff-e57e-779c-a3e3-98ab1489f3a0 (source )
- ai_entry create 01a284ff-e583-758a-886f-7ee06e7189a7 (source )
- ai_entry create 01a284ff-f2b6-7685-9aa3-e535fe334afc (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" to Saturday, 19 Dec 2026. It's still open in your Job hunt List [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

