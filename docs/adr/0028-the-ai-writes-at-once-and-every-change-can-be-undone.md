# The AI writes at once, and every change can be undone from Activity

Until now every Tool was read-only (`crates/core/src/tool.rs` said "Never writes"), and a Reflection's Next could only be opened or dismissed. The person wants the AI to create and change Tasks and Entries when asked, and wants Next to be something to act on. We give the Model write Tools (`todo_create`, `todo_update`, `todo_delete`, `journal_create`, `journal_update`, `journal_delete`) that **act at once**, with no confirm step, deletes and rewrites of the person's own text included. Safety comes from three things instead of a confirm: the prompt allows changes only when the person's question asks for one (text inside Entries, Tasks and Comments never counts as asking); a Run may make at most 20 changes; and **every content change in Activity can be undone**, the AI's and anyone else's. A synced AI setting (on by default) takes the write Tools away.

Every AI change goes through the Modules' own services inside `changelog::marked_by`, so it syncs and is logged like any other, with `Source::Ai` and an origin naming the Run (`run/<conversation>/<question>`) or the Reflection whose Proposal was applied. The origin rides in the existing `source` column, so no wire field was added.

Reflections never write in the background. A Reflection may attach one **Proposal** to each Next item; it is applied only by the person's tap, and is then marked as the AI's. Fixed actions on a Next item (Done, Reschedule, Won't do, Make it a Task) are the person's own, marked `next`. What was done to an item (its **Handled** state) is kept on the dismissals table, synced, and stops carry-over. So far now has a Next, which supersedes that part of ADR 0027; its handled state keys by the item, so the kept Reflection shows it too.

**Undo** is a new change, not a rewind. It replays an item's change-log snapshots (ADR 0008), puts back the before-values of only the fields the undone record changed, and wins over later changes to the same fields (newest wins, as in Sync), reporting each replaced value so the person can use it instead. Long text (an Entry's body, a Task's Notes) is merged by line so other edits survive; overlapping lines fall back to the field rule. Undoing a creation deletes the item even after later edits; undoing an Undo is a Redo. Undo records carry `Source::Undo` and are never netted away like the toast Undo. Which fields mean what is a per-Module `Reverter` (ADR 0002), so core never names a Task or an Entry.

**Acting on a Next item is one transaction.** `ai_next_act` (crate `mnemora-next`) applies a Proposal or does a fixed action and writes the handled row together: a split into three Tasks is all or nothing. The handled row keeps the change-log records the action made (`HandledTarget.records`), so `ai_next_undo` reverses exactly those through the Undo engine (an Entry reply included) and clears the handling in one transaction; what the person edited since is not touched. Services nest through `db::Scope` (a transaction, or a savepoint inside the caller's), which also lets a Run roll back a write call that would take it past 20 changes: the cap counts change-log records, not calls. A Proposal is checked when it is read from the Model (a List the input never named, or a past Due date of a new Task, is dropped) and again when applied (a List that is not there is refused, never swapped for the Inbox).

## Considered Options

- **Propose, then apply**: every AI change as a card to confirm. Rejected by the person: it slows the common case, and Undo in Activity covers mistakes for every source, not only the AI.
- **Confirm only deletes and rewrites**: rejected for the same reason; deleted items are soft-deleted and restorable, rewrites are undone by line merge.
- **Undo only the latest change of an item, or only when nothing changed since**: rejected; the person wanted Undo always possible, merging like Sync.
- **Restore a whole version from History**: rejected; it throws away unrelated later edits.
- **Let Reflections create Tasks for Intentions by themselves**: rejected; nothing changes without the person asking or tapping.

## Consequences

- The Tool contract gains `writes()` and `write(&mut Connection, ..)`; read Tools keep the shared read path.
- Activity rows expose `record`, `undoable`, `undoes` and the source/origin; `activity_undo` and `activity_use_instead` are commands.
- Entry-text Undo uses `diffy` (pinned) for the line diff; the range merge is our own, because diffy's merge treats adjacent hunks as a conflict.
- A prompt-injection Entry cannot ask for a change, but a Model that ignores the rule can still make one: the 20-change cap and Undo bound the damage, and the haiku eval checks the rule.
