# Reflections are kept, and made from a Digest the app builds

The AI answered questions about a period as a change-log ledger: the `activity` Tool (ADR 0021) gave the Model flat, equal-weight rows, the prompt told it to name every row, and a small Model (claude-haiku through the Local AI Wrapper) never read what was written. We now let the app do the sorting and the Model do the understanding. A per-Module **Digest** contract (`crates/core/src/digest/`, compile-time like the Describer, ADR 0002) builds a period's picture from the **current state** of the Journal and the Tasks (deleted Entries are simply absent, Entries come in full, Tasks are already weighed: finished with how long they waited, Slipping, bulk date clears and rollovers collapsed into triage), and uses the change log only as context for how things got there. Conversations call a `digest` Tool first, with a system prompt shaped by intent (Reflect, Recall, Focus, Patterns, Lookup) in place of the ledger rules; `activity` stays for exact lookups. On top of the Digest, the app keeps **Reflections**: one per finished Day (at 01:00), Week and Month, made by one Step each over app-built input (a Week from its Days, a Month from its Weeks), stored and synced with an id derived from the period so two devices converge (last made wins), refreshed quietly when something dated in the period changes, and ending in a structured **Next** whose Intentions the app carries over for three days. Yesterday's Next is shown on Home.

## Considered Options

- **Better prompt over the existing Tool loop**: rejected; the Model kept deciding what to read, which is what failed, and every fix was another prompt rule that a small Model followed unevenly.
- **An AI-written meaning note per Entry, then a second pass**: rejected for now; more Runs and stored data, and the whole Journal (about 30 KB) still fits one prompt.
- **Embeddings or semantic search**: rejected; a new dependency and index for a corpus small enough to read whole.
- **Reflections made only on request**: rejected; the person wants written Intentions to reach them the next morning without asking, and monthly patterns to build on weekly ones.

## Consequences

Reflections run Provider requests on their own, while the app is open, on the device's chosen Provider and Model (a Device setting, default the last used); a phone without a reachable Provider receives them by Sync. A Reflection is the AI's text, so a sync merge never raises a Conflict for it. The Activity amendment of ADR 0021's prompt paragraph is superseded by the intent-shaped prompt.
