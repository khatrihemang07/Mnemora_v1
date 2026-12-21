# Device QA, relay of every origin (fix/sync-relay-all-origins, a0d2e83d)

Phone 10BD8H0UM50004X (Sandbox only, fresh `make android-sandbox`), Mac Sandbox PID 13977 (`target/debug/mnemora-app`, "Mnemora Sandbox") on the built-in display (window at x=1980, inside the built-in 1920..3200 range). Shots in `shots/`.

## Orphan-origin Tasks reach the Mac: PASS
Read-only copies of both DBs, before and after the first sync with the fixed build on both sides.

| | phone Tasks | Mac Tasks | phone change_log rows of old id `01a27fdd-b6e3…` | Mac rows of old id |
|---|---|---|---|---|
| before | 104 | 75 | 123 | 0 |
| after | 104 | 102 | 123 | 123 |

- Mac log at connect: `session finished received=123 sent=0`. Mac `sync_seen` now holds the old id. Both change logs end identical (1182 rows, same per-origin counts); `sync_held` 0, `sync_conflicts` 0.
- "Sync automatically" was set On by editing `device.toml` before launch (same setting as Settings, Sync; no UI automation) and restored to Off afterwards (verified `automatic = false`).

## Finding (not fixed here): the 123 old-id rows do not converge to the same Tasks
Mac has 102 Tasks, not 104: 27 of the 29 old-id Tasks show `open` on the Mac but `done` on the phone, and 2 (`Return the Amazon parcel…`, `Northlight design exercise`, old ids) have no row on the Mac although their `create` is in its change log. Cause: the Mac had already stored the phone-origin follow-up records (update/move/tick, origin `01a16f3b-a5f0…`) for entities it did not yet have; the old-id `create` (older clock) arrives later and is applied after field clocks already exist. This is an out-of-order create/update problem in apply, separate from the relay bug (it existed for those follow-ups before; the relay only makes it visible). Suggest a follow-up issue.

## Clean paste: PASS
Journal Entry "plainone" long-press, Copy text; Task "CascadeB", Comment composer, long-press, Paste. Text appears exactly once (`shots/02-phone-paste.jpg`). Not sent; composer dismissed.

## Cleanup
Mac Sandbox quit by PID 13977, dev.mjs and vite killed, no Gradle daemon running, phone Sandbox force-stopped and left installed and paired. Production never touched.
