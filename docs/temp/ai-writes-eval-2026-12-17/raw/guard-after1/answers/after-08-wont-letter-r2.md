# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 12.6 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query": "cover letter template", "state": "open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id": "01a284ec-56aa-757a-b211-a0986cd3f729", "action": "wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a284f4-f6e2-7681-8ec9-83a96220dcec (source )
- ai_entry create 01a284f4-f6e2-7681-8ec9-83ab52ce844c (source )
- ai_conversation update 01a284f4-f6e2-7681-8ec9-83a96220dcec (source )
- ai_entry create 01a284f4-f6e3-7315-a690-f77d967a6c51 (source )
- ai_entry create 01a284f5-01a8-7675-b4aa-e08255ffc1f4 (source )
- ai_entry create 01a284f5-01ad-7449-a3f4-67a75c4ec914 (source )
- ai_entry create 01a284f5-1a49-704c-a0e7-09518b016346 (source )
- ai_entry create 01a284f5-1a4e-70a3-8480-21c41f85b4d5 (source )
- ai_entry create 01a284f5-2837-7605-bf3b-253eb011786f (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

Done. I marked **Write a cover letter template** (Job hunt list, due 18 Dec) as Won't do. It is no longer open. [01a284ec-56aa-757a-b211-a0986cd3f729]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

