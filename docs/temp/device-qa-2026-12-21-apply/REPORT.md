# Device QA, apply order (fix/sync-apply-order)

Mac Sandbox PID of `target/debug/mnemora-app`, window at x=1980 (built-in "Color LCD" range). Phone 10BD8H0UM50004X was only read (Sandbox database copied read-only with `run-as ... cat`); no build was installed on it, no Gradle ran. Production never touched. "Sync automatically" stayed Off (`automatic = false` before and after); no sync session was needed, the repair is local.

## Before / after, Mac Sandbox Tasks vs the phone copy

| | Mac before | Mac after repair | phone |
|---|---|---|---|
| Tasks (rows) | 102 | 104 | 104 |
| not deleted, `done` | 34 | 58 | 58 |
| not deleted, `open` | 37 | 15 | 15 |
| "Return the Amazon parcel", "Northlight design exercise" | no row | rows exist | rows exist |

- Startup log: `rebuilt rows that disagreed with the change log rows=37` on the first run; after a fix to partial groups (see below) the flag was cleared in the Sandbox and the second start logged `rows=10`.
- Compared per Task (state, closed time, deleted, list, sort key, priority, due date and time, repeat fields, title, notes, parent, created, understood) over the Mac and phone copies: 0 differences. Comments (46), Lists (12) and Journal entries (141) also equal.
- The 10 extra rows were Tasks whose newest When record came from the old device id and named only the Due date (the group was partial); the merge now takes the other members from the next newest record.
- Change log still 1182 rows; the repair writes no records (the log already held the facts). `sync_repairs` has one row (done flag).

Shot: `shots/01-mac-sandbox.jpg` (the Sandbox window after the repair).

## Cleanup
Mac Sandbox quit by PID, dev.mjs, vite and with-env gone, no gradle process.
