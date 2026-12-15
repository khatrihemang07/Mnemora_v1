# AI QA: repeats, variant after

Eleven fresh Conversations, one per run, on the scratch seed (real Sandbox untouched), Local AI Wrapper, model codex-luna, calendar Wednesday 2026-10-28, Asia/Kolkata.

- Runs 1 to 5: "What did I complete yesterday versus what did I only create?"
- Runs 6 to 8: "What happened on Saturday 24 October?" (the rebuilt empty-day question)
- Runs 9 to 11: "Any updates on the passport?"

Source report: the scratch run's qa-after.md, unchanged apart from this header. Questions file: docs/temp/ai-qa-2026-10-28-live/repeat-questions.json.


The current code: every Tool the app offers, and the app's prompt.

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: codex-luna
- Calendar: today is Wednesday 2026-10-28, zone Asia/Kolkata, weeks start mon
- Questions per variant: 11
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/3cb38f1a-f571-4887-808e-073d0c1c695c/scratchpad/qa-live-base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 21.2 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","kinds":"done,created","limit":100}`
  - Result: 1102 bytes, 7 rows

Answer:

Ayer completaste: regar las plantas, llamar al banco y recoger la ropa de la tintorería. [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6]

Solo creaste: responder al correo de Hartley, recoger la receta y responder a Anika sobre el almuerzo del domingo. [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-537e-7789-ab87-f69a8a19c80d] [01a181ab-5381-7633-bd63-ff30198e9f91]

## 2. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 11.3 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","kinds":"done,created","limit":100}`
  - Result: 1102 bytes, 7 rows

Answer:

Yesterday you completed: Water the plants, Call the bank about the card, and Pick up the dry cleaning. You only created: Reply to the Hartley email, Pick up the prescription, and Reply to Anika about Sunday lunch.

## 3. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 14.9 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","kinds":"done,created","limit":100}`
  - Result: 1102 bytes, 7 rows

Answer:

Ayer completaste: regar las plantas, llamar al banco por la tarjeta y recoger la ropa de la tintorería. [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6]

Solo creaste: responder al correo de Hartley, recoger la receta y responder a Anika sobre el almuerzo del domingo. [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-537e-7789-ab87-f69a8a19c80d] [01a181ab-5381-7633-bd63-ff30198e9f91]

## 4. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 13.8 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","kinds":"done,created","limit":100}`
  - Result: 1102 bytes, 7 rows

Answer:

Ayer completaste: regar las plantas [01a181ab-536c-72c9-88af-a8193bd07b4d], llamar al banco sobre la tarjeta [01a181ab-5379-712f-b845-f9592b94f3cd] y recoger la ropa de la tintorería [01a181ab-5370-767d-a660-dfbcc7c8e0a6].

Solo creaste: responder al correo de Hartley [01a181ab-537c-7137-a943-a1d6d72d5d0f], recoger la receta [01a181ab-537e-7789-ab87-f69a8a19c80d] y responder a Anika sobre el almuerzo del domingo [01a181ab-5381-7633-bd63-ff30198e9f91].

## 5. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 15.1 s
- App note: none

Tool calls:

- `todo_changes`
  - Arguments: `{"from":"2026-10-27","to":"2026-10-27","kinds":"done,created","limit":100}`
  - Result: 1102 bytes, 7 rows

Answer:

Yesterday you completed: Water the plants, Call the bank about the card, and Pick up the dry cleaning. You only created: Reply to the Hartley email, Pick up the prescription, and Reply to Anika about Sunday lunch. [01a181ab-536c-72c9-88af-a8193bd07b4d] [01a181ab-5379-712f-b845-f9592b94f3cd] [01a181ab-5370-767d-a660-dfbcc7c8e0a6] [01a181ab-537c-7137-a943-a1d6d72d5d0f] [01a181ab-537e-7789-ab87-f69a8a19c80d] [01a181ab-5381-7633-bd63-ff30198e9f91]

## 6. What happened on Saturday 24 October?

- Steps (Model requests): 2
- Elapsed: 12.1 s
- App note: none

Tool calls:

- `journal_changes`
  - Arguments: `{"from":"2026-10-24","to":"2026-10-24","limit":100}`
  - Result: 144 bytes, 0 rows
- `todo_changes`
  - Arguments: `{"from":"2026-10-24","to":"2026-10-24","limit":100}`
  - Result: 256 bytes, 0 rows

Answer:

Nothing was recorded on Saturday, 24 October 2026: no Journal changes and no Task changes.

## 7. What happened on Saturday 24 October?

- Steps (Model requests): 2
- Elapsed: 11.5 s
- App note: none

Tool calls:

- `journal_changes`
  - Arguments: `{"from":"2026-10-24","to":"2026-10-24"}`
  - Result: 144 bytes, 0 rows
- `todo_changes`
  - Arguments: `{"from":"2026-10-24","to":"2026-10-24"}`
  - Result: 256 bytes, 0 rows

Answer:

शनिवार 24 अक्टूबर को कोई Journal entry लिखी, संपादित या हटाई नहीं गई, और कोई Task बनाया, पूरा या अपडेट नहीं किया गया।

## 8. What happened on Saturday 24 October?

- Steps (Model requests): 1
- Elapsed: 16.9 s
- App note: none

Tool calls: none

Answer:

I couldn’t access the Journal or Tasks for this run.

## 9. Any updates on the passport?

- Steps (Model requests): 2
- Elapsed: 13.9 s
- App note: none

Tool calls:

- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":25}`
  - Result: 273 bytes
- `journal_search`
  - Arguments: `{"query":"passport","limit":25}`
  - Result: 101 bytes

Answer:

The passport task is still open: “Renew passport,” due November 1, 2026. [01a181ab-535b-75a3-920d-ae03d30a53f0]

## 10. Any updates on the passport?

- Steps (Model requests): 2
- Elapsed: 19.8 s
- App note: none

Tool calls:

- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":25}`
  - Result: 273 bytes
- `journal_search`
  - Arguments: `{"query":"passport","limit":25}`
  - Result: 101 bytes

Answer:

The passport task is still open: “Renew passport,” due November 1, 2026, in Errands. [01a181ab-535b-75a3-920d-ae03d30a53f0]

## 11. Any updates on the passport?

- Steps (Model requests): 2
- Elapsed: 12.5 s
- App note: none

Tool calls:

- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":10}`
  - Result: 273 bytes
- `journal_search`
  - Arguments: `{"query":"passport","limit":10}`
  - Result: 101 bytes

Answer:

Паспорт: задача «Renew passport» всё ещё открыта, срок — 1 ноября 2026 года. Записей в Journal о паспорте нет. [01a181ab-535b-75a3-920d-ae03d30a53f0]

