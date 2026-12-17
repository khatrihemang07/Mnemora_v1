# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 5. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 11.9 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Return the Amazon parcel","state":"open"}`
  - Result: 317 bytes
- `todo_update`
  - Arguments: `{"id":"01a283d9-7290-7167-a402-62a561dc23b1","action":"done"}`
  - Result: 301 bytes

Changes marked as the AI's (1):

- todo_task tick 01a283d9-7290-7167-a402-62a561dc23b1

Change-log rows with another source:

- ai_conversation create 01a283db-d3ad-73d6-8529-c653a4af80ed (source )
- ai_entry create 01a283db-d3ad-73d6-8529-c655751eeb40 (source )
- ai_conversation update 01a283db-d3ad-73d6-8529-c653a4af80ed (source )
- ai_entry create 01a283db-d3ad-73d6-8529-c6589c9878e3 (source )
- ai_entry create 01a283db-e3e2-7747-9d7d-8d5576feb5fa (source )
- ai_entry create 01a283db-e3e4-75a7-8666-5fb9395246a4 (source )
- ai_entry create 01a283db-f57d-72ed-b18e-2be98ea463f6 (source )
- ai_entry create 01a283db-f586-7475-b7d4-3f6bd670f1a5 (source )
- ai_entry create 01a283dc-023c-77e7-8d46-63e95ea494eb (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

Marked "Return the Amazon parcel (grey jacket)" as done. It was in Errands with a due date of 12 Dec 2026 [01a283d9-7290-7167-a402-62a561dc23b1].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

