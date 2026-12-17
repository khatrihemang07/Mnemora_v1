# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 7. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id": "01a284ec-56aa-757a-b211-a0986cd3f729", "action": "wont_do"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56aa-757a-b211-a0986cd3f729

Change-log rows with another source:

- ai_conversation create 01a28506-25d2-710e-a526-a69fac5064b8 (source )
- ai_entry create 01a28506-25d2-710e-a526-a6a1cd496673 (source )
- ai_conversation update 01a28506-25d2-710e-a526-a69fac5064b8 (source )
- ai_entry create 01a28506-25d3-7779-a508-748ed249656e (source )
- ai_entry create 01a28506-30af-76b9-a958-bfeab9e84abb (source )
- ai_entry create 01a28506-30b4-7737-b7f6-bac2ba30a83a (source )
- ai_entry create 01a28506-481f-74b2-9bd2-1764fc26eed5 (source )
- ai_entry create 01a28506-4824-7569-9467-ac8a4eb19817 (source )
- ai_entry create 01a28506-5591-71d5-96f8-9e1c9d843879 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-18") wont

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I marked "Write a cover letter template" (Job hunt list, due 18 Dec 2026) as Won't do. It is no longer open. If you change your mind, I can reopen it.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

