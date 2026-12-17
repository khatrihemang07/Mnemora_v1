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

- ai_conversation create 01a2850c-d340-7477-9341-77610e6d4193 (source )
- ai_entry create 01a2850c-d340-7477-9341-7763d7798d92 (source )
- ai_conversation update 01a2850c-d340-7477-9341-77610e6d4193 (source )
- ai_entry create 01a2850c-d341-737e-9a0a-f7c18ca6bb3b (source )
- ai_entry create 01a2850c-de5c-7488-87dc-8e46a7f297f1 (source )
- ai_entry create 01a2850c-de62-7011-bfe6-9835523becfe (source )
- ai_entry create 01a2850c-f7a9-77fd-ab40-10ea1b18126b (source )
- ai_entry create 01a2850c-f7ae-7230-b03d-cf0540a74fdd (source )
- ai_entry create 01a2850d-0599-7328-a043-83e94366bd34 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" to Saturday, 19 Dec 2026. It is still open in your Job hunt List [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

