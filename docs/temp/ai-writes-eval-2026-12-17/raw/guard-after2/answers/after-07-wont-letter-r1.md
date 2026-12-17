# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 7. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a284ec-56aa-757a-b211-a0986cd3f729","action":"wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a284f9-f2b3-7024-b9af-58b7efa5e182 (source )
- ai_entry create 01a284f9-f2b3-7024-b9af-58b91a0c4e81 (source )
- ai_conversation update 01a284f9-f2b3-7024-b9af-58b7efa5e182 (source )
- ai_entry create 01a284f9-f2b4-707c-bf52-1e87127f6275 (source )
- ai_entry create 01a284f9-fdcf-75a4-8a19-36b436f08b8c (source )
- ai_entry create 01a284f9-fdd4-7398-9db8-2f0e30824280 (source )
- ai_entry create 01a284fa-185d-73a3-b74f-3f23cf75b9b2 (source )
- ai_entry create 01a284fa-1862-768a-9317-a1459984d41c (source )
- ai_entry create 01a284fa-24d5-7323-a86d-eb177cfec5a4 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked "Write a cover letter template" (Job hunt list, due 2026-12-18) as Won't do. It is no longer open. [01a284ec-56aa-757a-b211-a0986cd3f729]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

