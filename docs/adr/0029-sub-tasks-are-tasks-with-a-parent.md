# Sub-tasks are Tasks with a parent

The glossary used to steer away from sub-tasks: a Task was broken down with `- [ ]` Checklist items in its notes, and Open steps asked before completing. The person wants real Sub-tasks, each with its own Due date, Priority, reminders and Comments, shown indented in Lists and on the widget. A **Sub-task is a Task row with a `parent_id`**, nested to any depth, always in its parent's List. Notes, Checklist items and Open steps stay exactly as they are: notes are content, not structure.

Rules, all in Rust (ADR 0001):

- Closing a parent (done or Won't do) closes every open descendant in the same transaction, undone together. Reopening the parent leaves them closed; reopening a Sub-task reopens its closed ancestors.
- Ticking the last open Sub-task does nothing to the parent.
- Deleting a parent soft-deletes the whole tree; Undo restores it.
- Moving a parent to another List moves the tree. A Sub-task has no List of its own.
- A repeating parent's next occurrence comes back with its Sub-tasks open; the done copy (ADR 0010) keeps which were ticked.
- Re-parenting happens only by dragging sideways while reordering; `parent_id` and `sort_key` (ADR 0012) change together.
- `parent_id` and `collapsed` sync as newest-wins values. If a merge would leave a cycle or a parent that is deleted or in another List, the Task is shown at top level until fixed: readers never trust the tree blindly.

## Considered Options

- **Restyle Checklist items as Sub-tasks**: rejected; they could not carry dates, priorities or Comments.
- **Replace Checklist items with Sub-tasks**: rejected; the person sees notes as free content unrelated to structure.
- **One level only**: rejected; the person wanted unlimited depth, as in the Todoist reference.

## Consequences

- List queries return tree order and direct-child counts (`done/total`).
- The native widget sheet (ADR 0025) mirrors the Sub-tasks section; the home-screen widget list shows parents only with a count.
- Today and Upcoming show a dated Sub-task as a flat row naming its parent.
