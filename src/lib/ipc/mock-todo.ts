/**
 * In-memory Todo for the browser-only IPC mock. Mirrors the rules in crates/todo (titles are
 * non-blank, one line and at most 500 characters; new Tasks go last; complete and reopen; Lists
 * with folded-unique names, delete choices with restore, and moving Tasks; Due dates with the
 * past-date and time-only rules, Today and Upcoming groups, Reschedule of the Overdue Tasks; Repeats that record
 * done copies, rewind, skip and the paged Done view). Every
 * result is a JSON copy, like real IPC: handing out live objects would let the UI mutate the
 * "database". The shared rule fixtures (fixtures/todo-rules.json) keep it in step with Rust.
 */

import type { TodoListsMergedEvent } from './bindings';
import { type Doc, textMerge, textOf } from './mock-sync-merge';
import { commentsHandlers } from './mock-todo-comments';
import { listsHandlers } from './mock-todo-lists';
import { repeatHandlers } from './mock-todo-repeat';
import { foldName } from './mock-todo-rules';
import {
  type Args,
  type Call,
  createTodoState,
  type Handlers,
  type StoredComment,
  type StoredList,
} from './mock-todo-state';
import type { Stored } from './mock-todo-subtasks';
import { tasksHandlers } from './mock-todo-tasks';
import { viewsHandlers } from './mock-todo-views';

export {
  epochDay,
  foldName,
  isTime,
  resetChecklist,
  resolveWhen,
  validateBody,
  validateEmoji,
  validateListName,
  validateTitle,
} from './mock-todo-rules';

export function createTodoMock(prefs: (key: string) => unknown = () => undefined) {
  const s = createTodoState(prefs);
  const {
    HELD_FIELDS,
    all,
    comments,
    find,
    findComment,
    held,
    lists,
    live,
    liveLists,
    ops,
    record,
    waiting,
  } = s;
  const call: Call = (cmd, a) => api.handle(cmd, a);
  const handlers: Handlers = {
    ...listsHandlers(s),
    ...viewsHandlers(s),
    ...commentsHandlers(s),
    ...repeatHandlers(s, call),
    ...tasksHandlers(s),
  };
  const api = {
    /** A live Comment's text (the Attachments mock asks, to keep a text-less Comment's last file). */
    commentBody: (id: string) => findComment(id)?.body,

    handles: (cmd: string) => cmd.startsWith('todo_') || cmd === 'activity_item',

    /** Whether an `editing_*` call is about a Task (the Journal takes the rest). */
    handlesEditing: (cmd: string, a: Args) =>
      cmd.startsWith('editing_') && a.entity === 'todo_task',

    /** Set by the IPC mock: a held change was merged when its editor let go. */
    onRemoteChange: undefined as (() => void) | undefined,
    /**
     * Set by the IPC mock: a held change and the person's own typing clashed when the editor let
     * go. The typing shows; the Conflict keeps the other text, as in Rust.
     */
    onHeldClash: undefined as
      | ((c: {
          task: Stored;
          field: 'title' | 'notes';
          base: string;
          showing: string;
          other: string;
        }) => void)
      | undefined,
    /** The change-log ops recorded so far, oldest first: a test seam, not a command. */
    ops: (): readonly string[] => ops,

    /**
     * What Sync does when another device made a List with the same name: that one is older, so it
     * survives with this List's Tasks added at its end, and this List goes. Returns the event the
     * app emits (none when there is no such List). A browser-only simulation, not a command.
     */
    simulateMerge(name: string | undefined, device: string): TodoListsMergedEvent | null {
      const loser = liveLists().find(
        (l) => name === undefined || foldName(l.name) === foldName(name),
      );
      if (!loser) return null;
      const now = Date.now();
      const survivor: StoredList = {
        id: crypto.randomUUID(),
        name: loser.name,
        emoji: null,
        sort_key: loser.sort_key,
        task_sort: 'manual',
        group_by: 'none',
        created_at: now,
        updated_at: now,
      };
      lists.push(survivor);
      for (const task of live().filter((t) => t.list_id === loser.id)) {
        task.list_id = survivor.id;
        task.updated_at = now;
        record(task, 'move');
      }
      loser.deleted = true;
      loser.updated_at = now;
      return {
        from_id: loser.id,
        from_name: loser.name,
        into_id: survivor.id,
        into_name: survivor.name,
        device,
      };
    },

    /**
     * Sync's view of the data (mock-sync-merge.ts): every List, Task and Comment as the fields the
     * merge knows, deleted ones too. A browser-only seam, not a command.
     */
    exportDocs(): Doc[] {
      const gone = (x: { deleted?: boolean; deleted_at?: number; updated_at: number }) =>
        x.deleted ? (x.deleted_at ?? x.updated_at) : null;
      return [
        ...lists.map((l) => ({
          entity: 'list' as const,
          id: l.id,
          values: {
            name: l.name,
            emoji: l.emoji,
            sort_key: l.sort_key,
            created_at: l.created_at,
            deleted_at: gone(l),
          },
        })),
        ...all.map((t) => ({
          entity: 'task' as const,
          id: t.id,
          values: {
            list_id: t.list_id,
            title: t.title,
            notes: t.notes,
            due_date: t.due_date,
            due_time: t.due_time,
            repeat_freq: t.repeat_freq,
            repeat_every: t.repeat_every,
            repeat_days: t.repeat_days,
            repeat_mode: t.repeat_mode,
            repeat_of: t.repeat_of,
            understood: t.understood,
            priority: t.priority,
            state: t.state,
            closed_at: t.closed_at,
            sort_key: t.sort_key,
            parent_id: t.parent_id,
            collapsed: t.collapsed,
            created_at: t.created_at,
            deleted_at: gone(t),
          },
        })),
        ...comments.map((c) => ({
          entity: 'comment' as const,
          id: c.id,
          values: {
            body: c.body,
            edited: c.edited,
            task_id: c.task_id,
            created_at: c.created_at,
            deleted_at: gone(c),
          },
        })),
      ];
    },

    /**
     * Takes in what a sync merged: the fields of these docs that differ from here are written, and
     * unknown ones are made. True when anything changed. A browser-only seam, not a command.
     */
    importDocs(docs: Doc[]): boolean {
      const now = Date.now();
      let changed = false;
      const write = (row: Record<string, unknown>, values: Record<string, unknown>) => {
        let touched = false;
        for (const [k, value] of Object.entries(values)) {
          if (k === 'deleted_at') {
            const gone = value !== null && value !== undefined;
            if (gone !== (row.deleted === true) || (gone && row.deleted_at !== value)) {
              row.deleted = gone;
              row.deleted_at = gone ? (value as number) : undefined;
              touched = true;
            }
          } else if (row[k] !== value) {
            row[k] = value;
            touched = true;
          }
        }
        if (touched) row.updated_at = now;
        changed ||= touched;
        return touched;
      };
      for (const d of docs.filter((x) => x.entity === 'list')) {
        const row = lists.find((l) => l.id === d.id);
        if (row) write(row as unknown as Record<string, unknown>, d.values);
        else {
          const fresh = {
            id: d.id,
            emoji: null,
            task_sort: 'manual',
            group_by: 'none',
            updated_at: now,
          };
          lists.push(fresh as unknown as StoredList);
          write(lists[lists.length - 1] as unknown as Record<string, unknown>, d.values);
        }
      }
      for (const d of docs.filter((x) => x.entity === 'task')) {
        const row = all.find((t) => t.id === d.id);
        if (row) {
          // A field an editor holds waits for it to let go; the other fields refresh now.
          const values = { ...d.values };
          for (const f of HELD_FIELDS) {
            const key = `${row.id}/${f}`;
            if (!held.has(key) || !(f in values)) continue;
            const text = String(values[f]);
            const pending = waiting.get(key);
            if (pending) pending.text = text;
            else if (row[f] !== text) waiting.set(key, { base: row[f], text });
            delete values[f];
          }
          if (write(row as unknown as Record<string, unknown>, values))
            record(row, row.deleted ? 'delete' : 'update', { deletedAt: row.deleted_at });
          continue;
        }
        const fresh = {
          id: d.id,
          repeat_freq: null,
          repeat_every: null,
          repeat_days: null,
          repeat_mode: null,
          repeat_of: null,
          understood: null,
          comment_count: 0,
          parent_id: null,
          collapsed: false,
          depth: 0,
          child_done: 0,
          child_total: 0,
          parent_title: null,
          updated_at: now,
        } as unknown as Stored;
        all.push(fresh);
        write(fresh as unknown as Record<string, unknown>, d.values);
        record(fresh, 'create');
      }
      for (const d of docs.filter((x) => x.entity === 'comment')) {
        const row = comments.find((c) => c.id === d.id);
        if (row) write(row as unknown as Record<string, unknown>, d.values);
        else {
          const fresh = { id: d.id, updated_at: now } as unknown as StoredComment;
          comments.push(fresh);
          write(fresh as unknown as Record<string, unknown>, d.values);
        }
      }
      return changed;
    },

    handle(cmd: string, a: Args): unknown {
      const run = handlers[cmd];
      if (run) return run(a);
      switch (cmd) {
        case 'editing_hold':
          held.add(`${a.entityId}/${a.scope}`);
          return null;
        case 'editing_release': {
          const key = `${a.entityId}/${a.scope}`;
          held.delete(key);
          const pending = waiting.get(key);
          waiting.delete(key);
          const row = find(a.entityId);
          const field = HELD_FIELDS.find((f) => f === a.scope);
          if (!pending || !row || !field) return null;
          // Rust (held.rs, texts.rs): the three-way merge of what waited and what was typed since.
          const typed = row[field];
          const merged =
            typed === pending.base
              ? pending.text
              : textOf(textMerge(pending.base, pending.text, typed));
          if (merged !== typed) {
            row[field] = merged;
            row.updated_at = Date.now();
            record(row, 'update');
            this.onRemoteChange?.();
          }
          // On a clash the typing shows (it is the newer) and the other text becomes a Conflict.
          if (typed !== pending.base && merged !== pending.text && typed !== pending.text)
            if (textMerge(pending.base, pending.text, typed).some((p) => 'clash' in p))
              this.onHeldClash?.({
                task: row,
                field,
                base: pending.base,
                showing: merged,
                other: pending.text,
              });
          return null;
        }
        default:
          return undefined;
      }
    },
  };
  return api;
}
