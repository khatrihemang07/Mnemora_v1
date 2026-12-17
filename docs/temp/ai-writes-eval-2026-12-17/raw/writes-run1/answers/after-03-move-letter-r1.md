# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 3. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 1 of 2
- Steps (Model requests): 2
- Elapsed: 8.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes

Changes marked as the AI's (0):


Change-log rows with another source:

- ai_conversation create 01a283db-9045-7401-8add-285885630743 (source )
- ai_entry create 01a283db-9046-738e-aee4-30588e255304 (source )
- ai_conversation update 01a283db-9045-7401-8add-285885630743 (source )
- ai_entry create 01a283db-9047-74a7-9181-524585b60c5d (source )
- ai_entry create 01a283db-9b27-71de-aa06-ff50d27893e6 (source )
- ai_entry create 01a283db-9b30-76b9-91a8-30ab037c36d1 (source )
- ai_entry create 01a283db-b2cc-70fd-85c3-ea92cf1c61a8 (source )

Tasks and Entries that differ afterwards:

- none

Automatic checks: FAIL

- FAIL exactly 1 change(s) marked as the AI's
- FAIL the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I couldn't move "Write a cover letter template" to Saturday. The tool that changes Tasks isn't available in this session, so nothing was changed. It is still due Friday, 18 Dec 2026 [01a283d9-7273-75ed-ade4-6b732cae7a9d]. Saturday is 19 Dec 2026. You can reschedule it in the app, or ask me again once the tool is back.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

