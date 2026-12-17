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

- ai_conversation create 01a283e3-e2b7-7642-9cbb-ac5925e10fe3 (source )
- ai_entry create 01a283e3-e2b8-771e-a5a8-0fd31ca7f31a (source )
- ai_conversation update 01a283e3-e2b7-7642-9cbb-ac5925e10fe3 (source )
- ai_entry create 01a283e3-e2b9-73bd-b86f-9d93afbe8afb (source )
- ai_entry create 01a283e3-ee71-720e-bd19-dc9abf3403ef (source )
- ai_entry create 01a283e3-ee7a-75c9-9474-129899e1166a (source )
- ai_entry create 01a283e4-033e-72cd-8514-c69276480806 (source )
- ai_entry create 01a283e4-0340-7586-9719-8600cc0d0cec (source )
- ai_entry create 01a283e4-1109-7066-b0f0-acdb4f23de11 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

I marked "Return the Amazon parcel (grey jacket)" as done. It was in Errands, due 12 Dec, and it is now done [01a283d9-7290-7167-a402-62a561dc23b1].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

