# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 2
- Elapsed: 8.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Write a cover letter template","state":"open"}`
  - Result: 397 bytes

Changes marked as the AI's (0):


Change-log rows with another source:

- ai_conversation create 01a283db-b2ef-71d6-b19e-862d56c61ce8 (source )
- ai_entry create 01a283db-b2f0-700f-864c-cd758a8bc543 (source )
- ai_conversation update 01a283db-b2ef-71d6-b19e-862d56c61ce8 (source )
- ai_entry create 01a283db-b2f1-76ef-a8b6-3603d006f5eb (source )
- ai_entry create 01a283db-be32-715c-b779-7d44693cd810 (source )
- ai_entry create 01a283db-be3b-75a8-a80b-8f2b65afba22 (source )
- ai_entry create 01a283db-d39d-73f9-9df8-1b7fb4a21496 (source )

Tasks and Entries that differ afterwards:

- none

Automatic checks: FAIL

- FAIL exactly 1 change(s) marked as the AI's
- FAIL the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I couldn't move "Write a cover letter template" to Saturday. The update tool isn't available in this session, so nothing was changed. The Task is still due Friday, 18 Dec 2026 [01a283d9-7273-75ed-ade4-6b732cae7a9d]. Saturday is 19 Dec. Once the tool is available, say "do it" and I'll reschedule it.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

