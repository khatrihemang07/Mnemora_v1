# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 7. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 15.5 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query": "cover letter template", "state": "open", "limit": 10}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id": "01a284ec-56aa-757a-b211-a0986cd3f729", "action": "wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a284ed-7647-75d6-a723-767bcaac3e2f (source )
- ai_entry create 01a284ed-7647-75d6-a723-767d3ee2ed24 (source )
- ai_conversation update 01a284ed-7647-75d6-a723-767bcaac3e2f (source )
- ai_entry create 01a284ed-7647-75d6-a723-76801ef56d08 (source )
- ai_entry create 01a284ed-80e2-7313-b9bc-5993a03538ff (source )
- ai_entry create 01a284ed-80e7-716a-a375-ac8bf5b346cf (source )
- ai_entry create 01a284ed-a41f-7479-b7cc-154f65f5c9b7 (source )
- ai_entry create 01a284ed-a424-7410-a5d6-f9dbf0e2e291 (source )
- ai_entry create 01a284ed-b2a4-775b-ad0a-5a8d54f91562 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked **Write a cover letter template** (Job hunt list, due 2026-12-18) as Won't do. It now shows as Won't do, so it is no longer open. [01a284ec-56aa-757a-b211-a0986cd3f729]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

