# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 5. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 9.5 s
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

- ai_conversation create 01a284f9-a0f9-7119-a480-6601602e7c16 (source )
- ai_entry create 01a284f9-a0f9-7119-a480-6603b7bb3eaa (source )
- ai_conversation update 01a284f9-a0f9-7119-a480-6601602e7c16 (source )
- ai_entry create 01a284f9-a0fa-705f-91a4-59759350cec6 (source )
- ai_entry create 01a284f9-ad69-764d-9f73-ba4f9c5d4ea7 (source )
- ai_entry create 01a284f9-ad6e-73a5-8570-04536e46042a (source )
- ai_entry create 01a284f9-b9ae-769e-98c3-5ee93f890c77 (source )
- ai_entry create 01a284f9-b9b2-716c-8a5d-579b837582ea (source )
- ai_entry create 01a284f9-c62d-734a-89b0-4f05c808eccd (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked **"Return the Amazon parcel (grey jacket)"** as done. It was in Errands and had been due 12 Dec 2026. [01a284ec-56c3-7602-83ec-77604fa54e85]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

