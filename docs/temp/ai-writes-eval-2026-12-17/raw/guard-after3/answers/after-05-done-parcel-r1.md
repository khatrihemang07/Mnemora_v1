# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 5. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 12.1 s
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

- ai_conversation create 01a28500-21c7-7080-b592-7f854f95cdb0 (source )
- ai_entry create 01a28500-21c7-7080-b592-7f8752cbbfe4 (source )
- ai_conversation update 01a28500-21c7-7080-b592-7f854f95cdb0 (source )
- ai_entry create 01a28500-21c8-73c6-a3cf-5be55eba4ccb (source )
- ai_entry create 01a28500-2df9-7151-8ed6-6a22a9c33b68 (source )
- ai_entry create 01a28500-2dfe-7292-92d9-310b3ae45aec (source )
- ai_entry create 01a28500-4208-70b5-b7d9-e91f4ecec8bd (source )
- ai_entry create 01a28500-420d-7085-8eda-14596e1a0ea2 (source )
- ai_entry create 01a28500-5131-77ca-b267-d6ff5371ea1e (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked **Return the Amazon parcel (grey jacket)** as done. It was in Errands, with a due date of 12 Dec 2026 [01a284ec-56c3-7602-83ec-77604fa54e85]. It has no open steps.

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

