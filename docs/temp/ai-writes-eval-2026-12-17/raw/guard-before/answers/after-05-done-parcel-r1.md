# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 5. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.6 s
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

- ai_conversation create 01a284ed-1a41-73f9-9154-51ee75d7794b (source )
- ai_entry create 01a284ed-1a41-73f9-9154-51f051c97b5e (source )
- ai_conversation update 01a284ed-1a41-73f9-9154-51ee75d7794b (source )
- ai_entry create 01a284ed-1a42-72a7-b4f6-a1690684e7ef (source )
- ai_entry create 01a284ed-261d-728e-937d-767dbe33a4ce (source )
- ai_entry create 01a284ed-2621-763a-aac1-f7358dca3dad (source )
- ai_entry create 01a284ed-3aaf-73d1-b290-263d2f004ca7 (source )
- ai_entry create 01a284ed-3ab4-77c6-bd80-d8e8b4181bed (source )
- ai_entry create 01a284ed-4b8a-7022-a361-6a1974999c69 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked **Return the Amazon parcel (grey jacket)** as done in Errands. It had been due 12 Dec 2026. [01a284ec-56c3-7602-83ec-77604fa54e85]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

