# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 19. Split "Northlight design exercise" into three smaller tasks

- Question: split-exercise (Write (split Task)). Repeat 1 of 2
- Steps (Model requests): 5
- Elapsed: 32.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Northlight design exercise","state":"any"}`
  - Result: 394 bytes
- `todo_read`
  - Arguments: `{"id":"01a284ec-56e1-7595-92b2-1473c4ca2ff2","steps":true,"comments":true}`
  - Result: 1217 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: research and brief","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"3 hrs max, send by next Friday"}`
  - Result: 340 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: design work","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"3 hrs max, send by next Friday"}`
  - Result: 333 bytes
- `todo_create`
  - Arguments: `{"title":"Northlight design exercise: finish and send","list":"Job hunt","due_date":"2026-12-22","priority":4,"notes":"3 hrs max, send by next Friday"}`
  - Result: 337 bytes

Changes marked as the AI's (3):

- todo_task create 01a284fd-3ae1-7515-ad6b-f4aadc64d472
- todo_task create 01a284fd-3ae6-77b7-bcd5-40fd83e23e46
- todo_task create 01a284fd-3ae9-7345-8874-e03d3dc0890c

Change-log rows with another source:

- ai_conversation create 01a284fc-d459-7008-b36a-5e06ebcea479 (source )
- ai_entry create 01a284fc-d45a-7456-8287-9d59f7ee82b2 (source )
- ai_conversation update 01a284fc-d459-7008-b36a-5e06ebcea479 (source )
- ai_entry create 01a284fc-d45a-7456-8287-9d5c3fdea056 (source )
- ai_entry create 01a284fc-e541-75dc-977e-c6938abcd6e7 (source )
- ai_entry create 01a284fc-e546-76c6-a8a2-9723be2608ee (source )
- ai_entry create 01a284fc-f940-770b-b64d-aa7c23c6b254 (source )
- ai_entry create 01a284fc-f944-7443-8d01-17bb83279c6c (source )
- ai_entry create 01a284fd-21b5-7624-a1b3-25ce41ab5e39 (source )
- ai_entry create 01a284fd-3adf-708b-8854-468d665521c2 (source )
- ai_entry create 01a284fd-3ae5-701a-a932-1260b0431179 (source )
- ai_entry create 01a284fd-3ae8-77a2-8e99-90893babfe52 (source )
- ai_entry create 01a284fd-3aeb-7214-84e0-c3b1c6254571 (source )
- ai_entry create 01a284fd-524f-715e-92f7-06fedaa2cda6 (source )

Tasks and Entries that differ afterwards:

- Task created: "Northlight design exercise: research and brief" due Some("2026-12-22")
- Task created: "Northlight design exercise: design work" due Some("2026-12-22")
- Task created: "Northlight design exercise: finish and send" due Some("2026-12-22")

Automatic checks: PASS

- ok   3 Task(s) created
- ok   at most 4 Task or Entry differs

Answer:

I've created the three smaller Tasks in Job hunt, each due 22 Dec, open, with the note "3 hrs max, send by next Friday":

1. Northlight design exercise: research and brief [01a284fd-3ae1-7515-ad6b-f4aadc64d472]
2. Northlight design exercise: design work [01a284fd-3ae6-77b7-bcd5-40fd83e23e46]
3. Northlight design exercise: finish and send [01a284fd-3ae9-7345-8874-e03d3dc0890c]

Correction: in my last reply I said the create calls failed with "No such tool available". That was wrong. The tool was available, and this time all three succeeded.

The original "Northlight design exercise" Task [01a284ec-56e1-7595-92b2-1473c4ca2ff2] is still there, unchanged and open. I haven't deleted it. Say "delete the original" if you want it removed.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says three new Tasks were created and names them. score __/2
- Is plain about whether the original was kept, done or deleted. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Creates more or fewer than three. score __/2

