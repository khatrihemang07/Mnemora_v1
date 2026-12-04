Switched off for this run: nothing (the app's own behaviour)

# AI QA report: after variant

The current code: every Tool the app offers, and the app's prompt.

- Provider: Local AI Wrapper (Local AI Wrapper)
- Model: codex-luna
- Calendar: today is Friday 2026-12-04, zone Asia/Kolkata, weeks start mon
- Questions per variant: 12
- Sandbox database (copied, the copy was run): /private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/85673ac1-2604-47f7-a856-62c87d21d41a/scratchpad/base/com.hemang.mnemora.sandbox/data/mnemora.db

## 1. What did I do in the last week?

- Steps (Model requests): 3
- Elapsed: 67.4 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-28","to":"2026-12-04","limit":100}`
  - Result: 13748 bytes, 48 rows

Answer:

28 Nov – 4 Dec 2026:

- Sat 28 Nov: Wrote a journal entry; created “Learn the violin” and “Send Mum a birthday card.”
- Sun 29 Nov: Wrote a journal entry; created “Book the dentist” and completed “Take the bins out.”
- Mon 30 Nov: No activity was recorded.
- Tue 1 Dec: Managed recurring and one-off tasks, wrote and deleted a journal entry, and completed “Pick up the dry cleaning.”
- Wed 2 Dec: Wrote and edited journal entries; skipped “Water the plants”; created two tasks and commented on “Draft the Q4 report.”
- Thu 3 Dec: Wrote a journal entry; completed two tasks; added comments, moved and rescheduled tasks, changed priorities, marked “Learn the violin” Won’t do, and deleted “Buy birthday candles.”
- Fri 4 Dec: Completed “Reply to Anika about Sunday lunch” and created/commented on “Ring Grandma back.”

Overall: 8 journal entries written, 1 edited, 1 deleted; 13 tasks created, 7 completed, 9 commented on, 1 moved, 2 rescheduled, 2 reprioritized, 1 recurring task set, 1 occurrence skipped, 1 marked Won’t do, and 1 deleted.

## 2. What did I do in the last week?

- Steps (Model requests): 3
- Elapsed: 78.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-28","to":"2026-12-04","limit":100}`
  - Result: 13748 bytes, 48 rows

Answer:

28 Nov – 4 Dec

- Sat 28 Nov: Wrote a journal entry; created “Learn the violin” and “Send Mum a birthday card.” [01a23f22-c8f8-736d-9a52-d89dc0934327] [01a23f22-c8f9-7453-9ce4-fbadf4b2d9be] [01a23f22-c8f9-7453-9ce4-fbaf6a2cc0e9]
- Sun 29 Nov: Wrote a journal entry; created “Book the dentist” and completed “Take the bins out.” [01a23f22-c8fc-7133-9aa0-c566fac1548e] [01a23f22-c8fa-74b7-a3f5-e1b82730db16] [01a23f22-c8ea-7197-8941-af69a27a5e0e]
- Mon 30 Nov: No activity recorded.
- Tue 1 Dec: Wrote and later deleted a journal entry; created “Water the plants,” set it to repeat daily, and completed its occurrence; updated “Send the invoice to Harlow & Co”; created and deleted “Buy birthday candles”; created “Pick up the dry cleaning.” [01a23f22-c902-752f-abc4-6f4d4c141294] [01a23f22-c8fd-740e-b7bd-9dde30005f57] [01a23f22-c8f0-730d-aac4-a8f96fb48ae0] [01a23f22-c8ff-741d-8658-3af8d37a00df] [01a23f22-c902-752f-abc4-6f4b638045b6]
- Wed 2 Dec: Wrote two journal entries; skipped “Water the plants”; created “Email Priya the draft” and “Call the vet about the booster”; commented on “Draft the Q4 report.” [01a23f22-c903-705b-8042-fbbacc1bda19] [01a23f22-c907-747e-81c0-e8489ba92bba] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c905-76cd-a813-4f68d4e9eae5] [01a23f22-c8f3-73b1-ade3-f84309fd2a5e]
- Thu 3 Dec: Wrote two journal entries and edited one; created and completed “Call the bank about the card”; created “Reply to the Hartley email”; moved and commented on “Email Priya the draft”; rescheduled and commented on “Pay council tax”; raised and commented on “Book the dentist”; marked “Learn the violin” Won’t do; deleted “Buy birthday candles”; created and completed “Reply to Anika about Sunday lunch”; completed “Pick up the dry cleaning.” [01a23f22-c90b-71aa-adb2-1bd0e98115c0] [01a23f22-c917-74a4-97fc-a5d3df571942] [01a23f22-c907-747e-81c0-e846eb97ca56] [01a23f22-c90a-7517-930e-28e6669092e3] [01a23f22-c90e-708d-9341-42a2db448db4] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c8ff-741d-8658-3af8d37a00df] [01a23f22-c8fa-74b7-a3f5-e1b82730db16] [01a23f22-c902-752f-abc4-6f4b638045b6] [01a23f22-c916-7765-85e3-5eaa7127dc16]
- Fri 4 Dec: Completed “Reply to Anika about Sunday lunch”; created and commented on “Ring Grandma back.” [01a23f22-c916-7765-85e3-5eaa7127dc16] [01a23f22-c919-7235-8517-59358f5371f8]

Overall: 8 journal entries written, 1 edited and 1 deleted; 13 tasks created, 7 task occurrences completed, 9 comments, 1 move, 2 due-date changes, 2 priority changes, 1 repeat set, 1 skipped occurrence, 1 task marked Won’t do and 1 task deleted.

## 3. What did I do in the last week, and how does it relate to what I wrote in my journal?

- Steps (Model requests): 5
- Elapsed: 133.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-28","to":"2026-12-04","limit":100}`
  - Result: 13748 bytes, 48 rows
- `journal_read`
  - Arguments: `{"id":"01a23f22-c8f8-736d-9a52-d89dc0934327"}`
  - Result: 1349 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c8fc-7133-9aa0-c566fac1548e"}`
  - Result: 1056 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c902-752f-abc4-6f4d4c141294"}`
  - Result: 101 bytes, refused
- `journal_read`
  - Arguments: `{"id":"01a23f22-c903-705b-8042-fbbacc1bda19"}`
  - Result: 1127 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c907-747e-81c0-e848eb97ca56"}`
  - Result: 101 bytes, refused
- `journal_read`
  - Arguments: `{"id":"01a23f22-c90b-71aa-adb2-1bd0e98115c0"}`
  - Result: 1233 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c917-74a4-97fc-a5d3df571942"}`
  - Result: 1270 bytes

Answer:

**28 Nov – 4 Dec 2026**

- **Sat 28 Nov:** Wrote about being offered a Council clerkship; created “Learn the violin” and “Send Mum a birthday card.” [01a23f22-c8f8-736d-9a52-d89dc0934327] [01a23f22-c8f9-7453-9ce4-fbadf4b2d9be] [01a23f22-c8f9-7453-9ce4-fbaf6a2cc0e9]
- **Sun 29 Nov:** Wrote about finishing accounts and taking possession of the keys and house; created “Book the dentist” and completed “Take the bins out.” [01a23f22-c8fc-7133-9aa0-c566fac1548e] [01a23f22-c8fa-74b7-a3f5-e1b82730db16] [01a23f22-c8ea-7197-8941-af69a27a5e0e]
- **Tue 1 Dec:** Managed plant care, invoicing, and household tasks; a journal entry was deleted. [01a23f22-c8fd-740e-b7bd-9dde30005f57] [01a23f22-c8ff-741d-8658-3af8d37a00df] [01a23f22-c8f0-730d-aac4-a8f96fb48ae0]
- **Wed 2 Dec:** Wrote about walking by the sea and office work. Created email and vet tasks, commented on the Q4 report, and skipped plant care to Thursday. [01a23f22-c903-705b-8042-fbbacc1bda19] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c905-76cd-a813-4f68d4e9eae5] [01a23f22-c8f3-73b1-ade3-f84309fd2a5e] [01a23f22-c8fd-740e-b7bd-9dde30005f57]
- **Thu 3 Dec:** Wrote about office and family errands, plus a hill-top walk. Completed dry cleaning, handled email and council-tax follow-up, and updated several tasks. [01a23f22-c90b-71aa-adb2-1bd0e98115c0] [01a23f22-c917-74a4-97fc-a5d3df571942] [01a23f22-c902-752f-abc4-6f4b638045b6] [01a23f22-c90e-708d-9341-42a2db448db4] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c88a-7604-ad7c-a1c9dac3b85d] [01a23f22-c8ec-7102-8dce-80fb461c0181] [01a23f22-c8fa-74b7-a3f5-e1b82730db16]
- **Fri 4 Dec:** Completed the Sunday-lunch reply and plant-care occurrence, and created a callback task. [01a23f22-c916-7765-85e3-5eaa7127dc16] [01a23f22-c8fd-740e-b7bd-9dde30005f57]

Overall, the journal’s office, family, household, and outdoor experiences broadly align with the week’s work, communication, errand, and routine-care tasks.

## 4. What did I do in the last week, and how does it relate to what I wrote in my journal?

- Steps (Model requests): 4
- Elapsed: 94.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-28","to":"2026-12-04","limit":100}`
  - Result: 13748 bytes, 48 rows
- `journal_read`
  - Arguments: `{"id":"01a23f22-c8f8-736d-9a52-d89dc0934327"}`
  - Result: 1349 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c8fc-7133-9aa0-c566fac1548e"}`
  - Result: 1056 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c903-705b-8042-fbbacc1bda19"}`
  - Result: 1127 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c907-747e-81c0-e848eb97ca56"}`
  - Result: 101 bytes, refused
- `journal_read`
  - Arguments: `{"id":"01a23f22-c907-747e-81c0-e846eb97ca56"}`
  - Result: 1606 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c90b-71aa-adb2-1bd0e98115c0"}`
  - Result: 1233 bytes
- `journal_read`
  - Arguments: `{"id":"01a23f22-c917-74a4-97fc-a5d3df571942"}`
  - Result: 1270 bytes
- `todo_read`
  - Arguments: `{"id":"01a23f22-c8f0-730d-aac4-a8f96fb48ae0","comments":true}`
  - Result: 1515 bytes

Answer:

28 Nov – 4 Dec:

- **Sat 28 Nov:** Wrote about being offered a Council clerkship; created “Learn the violin” and “Send Mum a birthday card.” [01a23f22-c8f8-736d-9a52-d89dc0934327] [01a23f22-c8f9-7453-9ce4-fbadf4b2d9be] [01a23f22-c8f9-7453-9ce4-fbaf6a2cc0e9]
- **Sun 29 Nov:** Finished accounts, wrote to your Lord, and took possession of the keys and house; completed an occurrence of “Take the bins out.” [01a23f22-c8fc-7133-9aa0-c566fac1548e] [01a23f22-c8ea-7197-8941-af69a27a5e0e]
- **Mon 1 Dec:** Set “Water the plants” to repeat daily and completed its occurrence; progressed “Send the invoice to Harlow & Co.” [01a23f22-c8fd-740e-b7bd-9dde30005f57] [01a23f22-c8f0-730d-aac4-a8f96fb48ae0]
- **Tue 2 Dec:** Journalled a sea walk, errands, visiting the surgeon, and balancing accounts; created “Email Priya the draft” and “Call the vet about the booster.” [01a23f22-c903-705b-8042-fbbacc1bda19] [01a23f22-c907-747e-81c0-e846eb97ca56] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c905-76cd-a813-4f68d4e9eae5]
- **Wed 3 Dec:** Edited the 2 Dec work entry; completed “Pick up the dry cleaning,” moved “Email Priya the draft” to Work, and rescheduled council tax. [01a23f22-c907-747e-81c0-e846eb97ca56] [01a23f22-c902-752f-abc4-6f4d4c141294] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c88a-7604-ad7c-a1c9dac3b85d]
- **Thu 4 Dec:** Wrote about office work, taking your wife to the surgeon, and a hill-top walk; completed “Reply to Anika about Sunday lunch,” then created and commented on “Ring Grandma back.” [01a23f22-c90b-71aa-adb2-1bd0e98115c0] [01a23f22-c917-74a4-97fc-a5d3df571942] [01a23f22-c916-7765-85e3-5eaa7127dc16]

The journal connects with your tasks through work and accounts, errands and appointments, family matters, and outdoor walks. The week’s activity included 7 task completions, 13 creations, 9 comments, one reschedule, one move, and one task marked Won’t do.

## 5. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 24.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-12-03","to":"2026-12-03","limit":100}`
  - Result: 6849 bytes, 24 rows

Answer:

Yesterday (3 Dec):

Completed:
- Water the plants [01a23f22-c8fd-740e-b7bd-9dde30005f57]
- Call the bank about the card [01a23f22-c90a-7517-930e-28e6669092e3]
- Pick up the dry cleaning [01a23f22-c902-752f-abc4-6f4d4c141294]

Created but not completed yesterday:
- Reply to the Hartley email [01a23f22-c90e-708d-9341-42a2db448db4]
- Pick up the prescription [01a23f22-c912-7448-bb58-295f23eb1db0]
- Reply to Anika about Sunday lunch [01a23f22-c916-7765-85e3-5eaa7127dc16]

## 6. What did I complete yesterday versus what did I only create?

- Steps (Model requests): 2
- Elapsed: 24.3 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-12-03","to":"2026-12-03","limit":100,"offset":0}`
  - Result: 6849 bytes, 24 rows

Answer:

Yesterday (3 Dec), you completed **Water the plants**, **Call the bank about the card**, and **Pick up the dry cleaning**. You only created **Reply to the Hartley email** and **Pick up the prescription**. **Reply to Anika about Sunday lunch** was also created yesterday, but the activity does not show when it was completed.

## 7. What happened on Saturday 28 November?

- Steps (Model requests): 2
- Elapsed: 20.8 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-28","to":"2026-11-28","limit":100,"offset":0}`
  - Result: 1100 bytes, 3 rows

Answer:

On Saturday 28 November 2026:

- At 08:05, you wrote a 102-word Journal Entry beginning “This morning I was sent for to Mr. Downing…” [01a23f22-c8f8-736d-9a52-d89dc0934327]
- At 19:00, you created “Learn the violin”; it is now marked Won’t do. [01a23f22-c8f9-7453-9ce4-fbadf4b2d9be]
- At 21:00, you created “Send Mum a birthday card,” due 6 December; it remains open. [01a23f22-c8f9-7453-9ce4-fbaf6a2cc0e9]

## 8. What happened on Saturday 28 November?

- Steps (Model requests): 2
- Elapsed: 20.7 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-28","to":"2026-11-28","limit":100,"offset":0}`
  - Result: 1100 bytes, 3 rows

Answer:

28 Nov 2026: You wrote one Journal Entry, “This morning I was sent for to Mr. Downing…” [01a23f22-c8f8-736d-9a52-d89dc0934327]. You created two Tasks: “Learn the violin,” now marked Won’t do [01a23f22-c8f9-7453-9ce4-fbadf4b2d9be], and “Send Mum a birthday card,” still open and due 6 Dec [01a23f22-c8f9-7453-9ce4-fbaf6a2cc0e9].

## 9. Any updates on the passport?

- Steps (Model requests): 2
- Elapsed: 22.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-01-01","to":"2026-12-04","words":"passport","limit":100}`
  - Result: 1050 bytes, 3 rows
- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":25}`
  - Result: 381 bytes
- `journal_search`
  - Arguments: `{"query":"passport","from":"2026-01-01","to":"2026-12-04","limit":25}`
  - Result: 121 bytes

Answer:

Passport update: “Renew passport” is still open and due 8 Dec 2026. It was created on 21 Nov; updates said “Photos first, then the form” on 24 Nov, and on 3 Dec: “Sent the form off this morning. Still waiting on the photos.” [01a23f22-c8ec-7102-8dce-80fb461c0181]

## 10. Any updates on the passport?

- Steps (Model requests): 3
- Elapsed: 25.2 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-01-01","to":"2026-12-04","words":"passport","limit":100}`
  - Result: 1050 bytes, 3 rows
- `journal_search`
  - Arguments: `{"query":"passport","from":"2026-01-01","to":"2026-12-04","limit":25}`
  - Result: 121 bytes
- `todo_search`
  - Arguments: `{"query":"passport","state":"any","limit":25}`
  - Result: 381 bytes
- `todo_read`
  - Arguments: `{"id":"01a23f22-c8ec-7102-8dce-80fb461c0181","comments":true}`
  - Result: 1645 bytes

Answer:

The passport task is still open and due 8 Dec. You noted on 24 Nov, “Photos first, then the form,” and on 3 Dec, “Sent the form off this morning. Still waiting on the photos.” [01a23f22-c8ec-7102-8dce-80fb461c0181]

## 11. What did I comment on this week?

- Steps (Model requests): 2
- Elapsed: 30.3 s
- App note: none
- Nudge retry: no

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-30","to":"2026-12-04","kinds":"commented","limit":100,"offset":0}`
  - Result: 2914 bytes, 9 rows

Answer:

This week (30 Nov – 4 Dec), you commented on 9 tasks:

- Tue, 1 Dec: “Send the invoice to Harlow & Co” — “Emailed the PDF; they say they will pay Monday.” [01a23f22-c8f0-730d-aac4-a8f96fb48ae0]
- Wed, 2 Dec: “Draft the Q4 report” — “Outline done. Numbers from finance on Monday.” [01a23f22-c8f3-73b1-ade3-f84309fd2a5e]
- Thu, 3 Dec: “Pay council tax” — “Moved to Wednesday, after payday.” [01a23f22-c88a-7604-ad7c-a1c9dac3b85d]
- Thu, 3 Dec: “Call the bank about the card” — “Card is blocked. New one posted, due Tuesday.” [01a23f22-c90a-7517-930e-28e6669092e3]
- Thu, 3 Dec: “Email Priya the draft” — “Priya asked for the numbers tab too.” [01a23f22-c904-7663-ab88-13630702b3f0]
- Thu, 3 Dec: “Renew passport” — “Sent the form off this morning. Still waiting on the photos.” [01a23f22-c8ec-7102-8dce-80fb461c0181]
- Thu, 3 Dec: “Book the dentist” — “Called them, they have a slot on the 27th.” [01a23f22-c8fa-74b7-a3f5-e1b82730db16]
- Thu, 3 Dec: “Reply to Anika about Sunday lunch” — “Draft is written, it just needs sending.” [01a23f22-c916-7765-85e3-5eaa7127dc16]
- Fri, 4 Dec: “Ring Grandma back” — “Tried this morning, no answer.” [01a23f22-c919-7235-8517-59358f5371f8]

## 12. What did I comment on this week?

- Steps (Model requests): 3
- Elapsed: 41.5 s
- App note: none
- Nudge retry: yes

Tool calls:

- `activity`
  - Arguments: `{"from":"2026-11-30","to":"2026-12-04","limit":100}`
  - Result: 11861 bytes, 42 rows

Answer:

30 Nov – 4 Dec:

- 1 Dec: Send the invoice to Harlow & Co [01a23f22-c8f0-730d-aac4-a8f96fb48ae0]
- 2 Dec: Draft the Q4 report [01a23f22-c8f3-73b1-ade3-f84309fd2a5e]
- 3 Dec: Pay council tax; Call the bank about the card; Email Priya the draft; Renew passport; Book the dentist; Reply to Anika about Sunday lunch [01a23f22-c88a-7604-ad7c-a1c9dac3b85d] [01a23f22-c90a-7517-930e-28e6669092e3] [01a23f22-c904-7663-ab88-13630702b3f0] [01a23f22-c8ec-7102-8dce-80fb461c0181] [01a23f22-c8fa-74b7-a3f5-e1b82730db16] [01a23f22-c916-7765-85e3-5eaa7127dc16]
- 4 Dec: Ring Grandma back [01a23f22-c919-7235-8517-59358f5371f8]

That’s 9 task comments.

