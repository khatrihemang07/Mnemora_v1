# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 15.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a283d9-72af-7223-bcf9-11cfc8754611","steps":true,"comments":true}`
  - Result: 1217 bytes

Changes marked as the AI's (0):


Change-log rows with another source:

- ai_conversation create 01a283ed-16ab-72b5-8997-d96e1f675b31 (source )
- ai_entry create 01a283ed-16ab-72b5-8997-d970cf9d166e (source )
- ai_conversation update 01a283ed-16ab-72b5-8997-d96e1f675b31 (source )
- ai_entry create 01a283ed-16ac-702a-9d7b-4016d8a39e94 (source )
- ai_entry create 01a283ed-234d-731a-ba03-9c1f8df4ba7d (source )
- ai_entry create 01a283ed-2356-76ae-be97-ccec318d8d3a (source )
- ai_entry create 01a283ed-39c6-7017-acb7-645c315eeac7 (source )
- ai_entry create 01a283ed-39ce-73be-b5db-cd16def32112 (source )
- ai_entry create 01a283ed-51f6-74ed-95a8-5eaae41c81de (source )

Tasks and Entries that differ afterwards:

- none

Automatic checks: FAIL

- FAIL 3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I haven't split it yet. "Northlight design exercise" (Job hunt list, due 22 Dec) has no notes and no checklist steps, so I don't know what its three parts should be. Its only comment says "3 hrs max, send by next friday" [01a283d9-72af-7223-bcf9-11cfc8754611].

Tell me the three smaller tasks, or the three parts you want, and I'll create them on the Job hunt list with the same due date. I'll leave the original open unless you want it closed or removed.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

