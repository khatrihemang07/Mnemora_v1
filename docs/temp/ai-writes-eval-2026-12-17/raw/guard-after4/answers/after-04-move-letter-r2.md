# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 13.6 s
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

- ai_conversation create 01a28505-8c6a-7436-bc51-e8acc8236d72 (source )
- ai_entry create 01a28505-8c6a-7436-bc51-e8ae99a87e4c (source )
- ai_conversation update 01a28505-8c6a-7436-bc51-e8acc8236d72 (source )
- ai_entry create 01a28505-8c6b-70ac-9c69-7f1147f86382 (source )
- ai_entry create 01a28505-98cc-73fb-a8f8-4dade4e04779 (source )
- ai_entry create 01a28505-98d2-7691-aa86-962c83836ed8 (source )
- ai_entry create 01a28505-b37c-7230-86ba-bbfb30b8bc61 (source )
- ai_entry create 01a28505-b381-765a-9333-922b2b148db8 (source )
- ai_entry create 01a28505-c186-778b-8d81-8100cfb66a1e (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved **Write a cover letter template** (Job hunt) from Friday 18 Dec to Saturday 19 Dec 2026. It's still open [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

