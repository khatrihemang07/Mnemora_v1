# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 9.8 s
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

- ai_conversation create 01a28500-b3b7-7103-9a43-dc60a042265c (source )
- ai_entry create 01a28500-b3b7-7103-9a43-dc62ba15eaca (source )
- ai_conversation update 01a28500-b3b7-7103-9a43-dc60a042265c (source )
- ai_entry create 01a28500-b3b8-701b-8b15-5970c6da45b9 (source )
- ai_entry create 01a28500-be50-7446-b2b1-dd2d4a1f1a51 (source )
- ai_entry create 01a28500-be55-7799-9ee3-651c52b7e320 (source )
- ai_entry create 01a28500-caa4-72b9-97f8-1f69ba7d1982 (source )
- ai_entry create 01a28500-caaa-74b3-b4a6-95d5cf51659a (source )
- ai_entry create 01a28500-da28-73e2-b0a1-3d47f62d671c (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked **Write a cover letter template** (Job hunt list) as Won't do. It was due 18 Dec 2026 and is now closed [01a284ec-56aa-757a-b211-a0986cd3f729].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

