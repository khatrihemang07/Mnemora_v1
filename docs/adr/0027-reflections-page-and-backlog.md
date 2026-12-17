# Reflections are their own page, and older ones come from a per-device Backlog

Reflections began as the second tab of the AI page ([ADR 0026](0026-reflections-from-an-app-made-digest.md)): a list stacked seven at a time, one Reflection open with a ‹ › pager and no way to jump to a date. The scheduler makes only the last seven finished Days, their Weeks and the last Month, so an older period needs a request, and an old Week or Month made without its parts is written from thin input. The person wants to move between dates easily and to have Reflections made for older periods that have records.

Reflections become their own page, `/ai/reflections?kind=day&date=YYYY-MM-DD`, with its own nav entry (sidebar, More, the phone swipe walk, the tab bar), while staying in the AI Module: the Module is still one switch in Settings, one set of Provider settings and one Reflections loop. A Module may therefore declare more than one nav entry, each its own stop with its own label, icon, order and remembered place; the order is Todo, Reflections, AI, Sync. The AI page loses its Reflections tab, and old links are rewritten to the new address.

The page is Day · Week · Month with a date picker. **So far** (the current, unfinished period) is made on request and kept in memory only for the app session: never stored, never synced, no Next. Older periods go into a **Backlog**, stored on this device only (a Device setting, not synced), that one loop works through after the due work in the seven-day window, oldest first, Days then Weeks then Month. A Provider that cannot be reached (offline, a timeout, the app sent to the background mid-request) is waiting, not a failure: the Backlog says it waits for that Provider and goes on by itself when it can be reached again, as the due work does. It stops at the first failure that will not mend itself (a rejected key, a Model that is not there, an answer that cannot be used, a limit reached) and keeps what it made ("Made 9 of 36 · stopped: reason · Try again"); quiet periods are skipped, not failures. Making a Week first makes its missing Days, and a Month its missing Weeks, so the input is as rich as a recent one's (the cascade). A Reflection older than the 35-day refresh span is never remade in the background; when records dated in it changed after it was made, it is flagged on open ("Records changed since this was made") and the person chooses to make it again.

## Considered Options

- **Keep the tab on the AI page and add a picker**: rejected; the page needs its own phone bottom bar and keys, and a tab hides it from the walk, More and the tab bar.
- **A separate Module for Reflections**: rejected; it would need its own switch, Provider settings and loop, though it is the same AI.
- **Make every period with records automatically, back to the first Entry**: rejected; it spends Provider requests the person never asked for, on a phone that may be metered.
- **A synced queue**: rejected; the Provider is a Device choice and two devices would race to make the same periods. The Reflections themselves still sync, with an id derived from the period.
- **Skip a failed period and continue**: rejected; a failure is usually the Provider (a bad key, out of quota) and the next period would fail too. Stopping with the reason and one-tap retry is clearer. An unreachable Provider is different: nothing is wrong with the period or the settings, so the Backlog waits and goes on by itself instead of asking for a tap.
- **Remake old Reflections when their records change**: rejected; it would reopen cost on every old edit. Flagging leaves the choice with the person.

## Consequences

- The router's manifest gains extra nav entries; the shell treats each as a stop (walk, Module memory, tab bar chooser, More, palette).
- `R` opens the page from anywhere; on it ←/→ step, D/W/M switch kind, `.` jumps to the current period and `/` opens the picker. `T` and `G` keep their app-wide meaning.
- The loop keeps running on any device with a reachable Provider; the phone pauses it while the app is in the background.
- The pager row and bottom kind bar are `data-no-pager` regions (amendment to [ADR 0023](0023-one-swipe-between-modules.md)).
