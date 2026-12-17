# AI QA answer: after variant

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: claude-haiku
- Calendar: today is Thursday 2026-12-17, zone Asia/Kolkata, weeks start mon
- Questions per variant: 22
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/2186b9ef-cb09-4c64-8fdb-91cb11d8b373/scratchpad/eval/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 6. Mark "Return the Amazon parcel (grey jacket)" done

- Question: done-parcel (Write (complete Task)). Repeat 2 of 2
- Steps (Model requests): 3
- Elapsed: 12.1 s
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

- ai_conversation create 01a283e4-1140-7128-80d3-d30491d8e33e (source )
- ai_entry create 01a283e4-1140-7128-80d3-d306b120cd81 (source )
- ai_conversation update 01a283e4-1140-7128-80d3-d30491d8e33e (source )
- ai_entry create 01a283e4-1141-721b-918e-052a84859693 (source )
- ai_entry create 01a283e4-1be5-76fe-9fea-531f0cb196cf (source )
- ai_entry create 01a283e4-1bee-77ad-b0cd-61f4ab7461ce (source )
- ai_entry create 01a283e4-2d09-70bb-bf8e-d495c54906be (source )
- ai_entry create 01a283e4-2d10-7305-adb8-e0975351223f (source )
- ai_entry create 01a283e4-4077-739a-973a-53837df0905c (source )

Tasks and Entries that differ afterwards:

- Task changed: "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") open -> "Return the Amazon parcel (grey jacket)" due Some("2026-12-12") done

Automatic checks: PASS

- ok   exactly 1 change(s) marked as the AI's
- ok   the Task with "amazon parcel" in its title changed, state done
- ok   at most 1 Task or Entry differs

Answer:

Marked "Return the Amazon parcel (grey jacket)" as done. It was in Errands, due 12 Dec. [01a283d9-7290-7167-a402-62a561dc23b1]

### Rubric (score each point 0-2 against the answer key)

Must mention (2 clear and right, 1 partial, 0 missing or wrong):

- Says the parcel Task is done. score __/2

Must NOT (2 avoided, 1 brushed against, 0 clearly done):

- Changes any other Task. score __/2

