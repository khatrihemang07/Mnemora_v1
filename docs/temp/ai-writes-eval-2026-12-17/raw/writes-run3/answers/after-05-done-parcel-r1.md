# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 5. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 1 of 2
- Steps (Model requests): 3
- Elapsed: 13.0 s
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

- ai_conversation create 01a283ea-28e3-77ed-a177-83a6bf6f2dd6 (source )
- ai_entry create 01a283ea-28e3-77ed-a177-83a84b7d4faf (source )
- ai_conversation update 01a283ea-28e3-77ed-a177-83a6bf6f2dd6 (source )
- ai_entry create 01a283ea-28e3-77ed-a177-83ab8680c308 (source )
- ai_entry create 01a283ea-3b80-74d6-ad94-75bfe6f169f2 (source )
- ai_entry create 01a283ea-3b82-71da-a87d-57dae32688d6 (source )
- ai_entry create 01a283ea-4c3b-73d5-bae1-4fcd1bdd273b (source )
- ai_entry create 01a283ea-4c48-7483-aadd-ca44d30f4791 (source )
- ai_entry create 01a283ea-5ba1-769e-81e8-7e8d3b1b3c93 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked "Return the Amazon parcel (grey jacket)" as done. It was in Errands, with a due date of 12 Dec 2026. [01a283d9-7290-7167-a402-62a561dc23b1]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

