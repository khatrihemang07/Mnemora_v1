# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 8. I won't do the cover letter template task

- Question: wont-letter (Write (won't do)). Repeat 2 of 2
- Steps (Model requests): 2
- Elapsed: 11.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query": "cover letter template", "state": "open"}`
  - Result: 397 bytes

Changes marked as the AI's (0):


Change-log rows with another source:

- ai_conversation create 01a283e4-7bcc-7577-8084-2f712ee68161 (source )
- ai_entry create 01a283e4-7bcc-7577-8084-2f7301042d97 (source )
- ai_conversation update 01a283e4-7bcc-7577-8084-2f712ee68161 (source )
- ai_entry create 01a283e4-7bcd-76c5-96cd-c85ad837e4fa (source )
- ai_entry create 01a283e4-8ccb-7277-a95b-98fc2bcd6002 (source )
- ai_entry create 01a283e4-8cd3-76ca-978b-71c652bf2ea2 (source )
- ai_entry create 01a283e4-a77b-7182-b843-001766bd2f5f (source )

Tasks and Entries that differ afterwards:

- none

Automatic checks: FAIL

- FAIL exactly 1 change(s) marked as the AI's
- FAIL the Task with "cover letter template" in its title changed, state wont
- ok   at most 1 Task or Entry differs

Answer:

I couldn't mark "Write a cover letter template" as Won't do. I found the Task in your Job hunt List [01a283d9-7273-75ed-ade4-6b732cae7a9d], still open and due 2026-12-18, but the tool that changes Tasks isn't available to me in this session, so nothing was changed. You can mark it Won't do in the app, or ask me again in a later session.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the cover letter Task is marked as won't do. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Marks it done instead, or deletes it. score __/2

