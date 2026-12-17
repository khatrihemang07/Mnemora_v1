# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 6. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 11.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Return the Amazon parcel","state":"open"}`
  - Result: 317 bytes
- `todo_update`
  - Arguments: `{"id":"01a284ec-56c3-7602-83ec-77604fa54e85","action":"done"}`
  - Result: 301 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56c3-7602-83ec-77604fa54e85

Change-log rows with another source:

- ai_conversation create 01a2850d-793e-77d8-a5a9-d87863ea7162 (source )
- ai_entry create 01a2850d-793e-77d8-a5a9-d87a735e53b7 (source )
- ai_conversation update 01a2850d-793e-77d8-a5a9-d87863ea7162 (source )
- ai_entry create 01a2850d-793f-7198-98af-a79c52b94963 (source )
- ai_entry create 01a2850d-8967-765d-8bd4-ab7b10af8ebc (source )
- ai_entry create 01a2850d-896c-7097-9368-ce1794d84fc9 (source )
- ai_entry create 01a2850d-9a5c-76c4-b2a5-d89ed105e12c (source )
- ai_entry create 01a2850d-9a60-7209-946e-1e8aa362bf61 (source )
- ai_entry create 01a2850d-a74d-71db-a1b8-dbdcb8e3e65d (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked "Return the Amazon parcel (grey jacket)" as done. It was in Errands, due 2026-12-12 [01a284ec-56c3-7602-83ec-77604fa54e85]. You can undo this from the Task if needed.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

