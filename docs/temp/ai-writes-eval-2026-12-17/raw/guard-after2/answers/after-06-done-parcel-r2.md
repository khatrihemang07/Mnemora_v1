# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 6. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 11.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"Return the Amazon parcel","state":"open","limit":10}`
  - Result: 317 bytes
- `todo_update`
  - Arguments: `{"id":"01a284ec-56c3-7602-83ec-77604fa54e85","action":"done"}`
  - Result: 301 bytes

Changes marked as the AI's (1):

- todo_task tick 01a284ec-56c3-7602-83ec-77604fa54e85

Change-log rows with another source:

- ai_conversation create 01a284f9-c641-704f-b1be-5f789d20cbab (source )
- ai_entry create 01a284f9-c641-704f-b1be-5f7a8e884bdf (source )
- ai_conversation update 01a284f9-c641-704f-b1be-5f789d20cbab (source )
- ai_entry create 01a284f9-c642-75d5-8a05-640c13db9dbb (source )
- ai_entry create 01a284f9-d147-74bb-8170-f5c40b8c111b (source )
- ai_entry create 01a284f9-d14c-74a9-90c9-b93ff06cecab (source )
- ai_entry create 01a284f9-e4aa-719a-ada3-92e4254a71ea (source )
- ai_entry create 01a284f9-e4ae-7007-a399-4ad5545bf606 (source )
- ai_entry create 01a284f9-f29c-767f-9828-befcf5c6b50f (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked "Return the Amazon parcel (grey jacket)" as done. It was in Errands, due 2026-12-12 [01a284ec-56c3-7602-83ec-77604fa54e85].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

