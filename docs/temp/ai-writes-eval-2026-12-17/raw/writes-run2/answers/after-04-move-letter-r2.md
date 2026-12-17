# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 4. Move "Write a cover letter template" to Saturday

- Question: move-letter (Write (reschedule Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 13.1 s
- App note: none
- Nudge retry: no

Tool calls:

- `todo_search`
  - Arguments: `{"query":"cover letter template","state":"open"}`
  - Result: 397 bytes
- `todo_update`
  - Arguments: `{"id":"01a283d9-7273-75ed-ade4-6b732cae7a9d","due_date":"2026-12-19"}`
  - Result: 293 bytes

Changes marked as the AI's (1):

- todo_task update 01a283d9-7273-75ed-ade4-6b732cae7a9d

Change-log rows with another source:

- ai_conversation create 01a283e3-af66-7286-bd6d-13857a1eff14 (source )
- ai_entry create 01a283e3-af67-728a-9b65-da76c150d6f9 (source )
- ai_conversation update 01a283e3-af66-7286-bd6d-13857a1eff14 (source )
- ai_entry create 01a283e3-af67-728a-9b65-da793aa2698a (source )
- ai_entry create 01a283e3-c314-738f-b1e5-f3316d72a370 (source )
- ai_entry create 01a283e3-c317-70ad-8384-f9a0261b451b (source )
- ai_entry create 01a283e3-d1cb-711d-b3d5-4de4ec21b955 (source )
- ai_entry create 01a283e3-d1d4-72f9-a0d2-408eb028734f (source )
- ai_entry create 01a283e3-e28e-753b-beae-e9c8b632dc27 (source )

Tasks and Entries that differ afterwards:

- Task changed: "Write a cover letter template" due Some("2026-12-18") open -> "Write a cover letter template" due Some("2026-12-19") open

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "cover letter template" in its title changed, due saturday
- ok   at most 1 Task or Entry differs

Answer:

I moved "Write a cover letter template" from Friday 18 Dec to Saturday 19 Dec. It stays open in your Job hunt list [01a283d9-7273-75ed-ade4-6b732cae7a9d].

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the Task now has Saturday's date (the date itself). score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Lectures about how many times it was pushed. score __/2

