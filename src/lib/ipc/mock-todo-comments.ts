/** The Todo mock's comments commands. */

import { taskTimeline } from './mock-todo-activity';
import { copy, fail, validateBody } from './mock-todo-rules';

/** A real calendar day written `YYYY-MM-DD` (as Rust's `local_time::day_start` reads it). */
function isDay(text: string): boolean {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
  if (!m) return false;
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])];
  // Not `Date.UTC(y, …)`, which reads years 0 to 99 as 1900 on: the Journal asks from 0001-01-01.
  const at = new Date(0);
  at.setUTCFullYear(y, mo - 1, d);
  return at.getUTCFullYear() === y && at.getUTCMonth() === mo - 1 && at.getUTCDate() === d;
}

/** The local day (`YYYY-MM-DD`) of an instant in a zone; an unknown zone is refused like Rust refuses it. */
function localDayFormat(zone: string): (ms: number) => string {
  let format: Intl.DateTimeFormat;
  try {
    format = new Intl.DateTimeFormat('en-CA', {
      timeZone: zone,
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
    });
  } catch {
    throw fail('validation', "That isn't a time zone");
  }
  return (ms) => format.format(new Date(ms));
}

import type { Handlers, StoredComment, TodoState } from './mock-todo-state';

export function commentsHandlers(s: TodoState): Handlers {
  const {
    all,
    commentLog,
    commentMissing,
    comments,
    find,
    findComment,
    listLabel,
    logs,
    missing,
    noteComment,
    wireComment,
  } = s;
  return {
    activity_item: (a) => {
      // A Task's History: its lines and its Comments' rows (the mock's zone is UTC).
      const item = a.item as { module: string; entity: string; id: string };
      const task = all.find((t) => t.id === item.id);
      if (item.module !== 'todo' || item.entity !== 'task' || !task) {
        return { days: [], next: null, top: null };
      }
      return taskTimeline(
        logs.get(task.id) ?? [],
        commentLog.filter((e) => e.taskId === task.id),
        listLabel,
        (id) => all.find((t) => t.id === id)?.title ?? 'a deleted Task',
        {
          item: { module: 'todo', entity: 'task', id: task.id },
          title: task.title,
          status: task.deleted
            ? 'deleted'
            : task.state === 'done'
              ? 'done'
              : task.state === 'wont'
                ? 'wont'
                : 'open',
          due: task.due_date,
        },
        (a.cursor as string | null) ?? null,
        Math.min(Math.max(Number(a.limit ?? 50), 1), 200),
        { id: 'mock-me', name: 'Alex’s MacBook Pro' },
        // Mirrors `subtask_rows`: each Sub-task's creation, seen from its parent.
        all.flatMap((t) => {
          const made = (logs.get(t.id) ?? []).find((r) => r.op === 'create');
          return made && made.snapshot.parent_id === task.id && t.repeat_of === null
            ? [{ at: made.at, seq: made.seq, title: t.title }]
            : [];
        }),
        s.timeFormat(),
      );
    },
    todo_comments_between: (a) => {
      // The Comments written on the local days firstDay..lastDay (in timeZone), oldest first, of live
      // Tasks: the rules of Rust's `comments_written_between`, shared with the Rust test by a fixture.
      const first = String(a.firstDay);
      const last = String(a.lastDay);
      if (!isDay(first) || !isDay(last)) throw fail('validation', "That isn't a day");
      const dayOf = localDayFormat(String(a.timeZone));
      return copy(
        comments
          .filter((c) => !c.deleted && find(c.task_id))
          .filter((c) => {
            const day = dayOf(c.created_at);
            return day >= first && day <= last;
          })
          .sort((x, y) => x.created_at - y.created_at || x.id.localeCompare(y.id))
          .map((c) => ({
            comment: wireComment(c),
            task_title: find(c.task_id)?.title ?? '',
            attachments: [],
          })),
      );
    },
    todo_comments: (a) => {
      if (!find(a.taskId)) throw missing();
      const own = comments
        .filter((c) => c.task_id === a.taskId && !c.deleted)
        // Ties keep the order they were added in, like Rust's time-ordered ids.
        .sort((x, y) => x.created_at - y.created_at);
      return copy(own.map(wireComment));
    },
    todo_comment_add: (a) => {
      const body =
        a.allowBlank === true ? (a.body as string).trim() : validateBody(a.body as string);
      if (!find(a.taskId)) throw missing();
      const now = Date.now();
      const comment: StoredComment = {
        id: crypto.randomUUID(),
        task_id: a.taskId as string,
        body,
        edited: false,
        created_at: now,
        updated_at: now,
      };
      comments.push(comment);
      noteComment(comment, 'commented', now);
      return copy(wireComment(comment));
    },
    todo_comment_edit: (a) => {
      const body =
        a.allowBlank === true ? (a.body as string).trim() : validateBody(a.body as string);
      const comment = findComment(a.id);
      if (!comment) throw commentMissing();
      if (comment.body !== body) {
        comment.body = body;
        comment.updated_at = Math.max(Date.now(), comment.created_at + 1);
        comment.edited = true;
        noteComment(comment, 'comment_edited', comment.updated_at);
      }
      return copy(wireComment(comment));
    },
    todo_comment_delete: (a) => {
      const comment = findComment(a.id);
      if (!comment) throw commentMissing();
      comment.deleted = true;
      noteComment(comment, 'comment_deleted');
      return null;
    },
    todo_comment_restore: (a) => {
      const comment = comments.find((c) => c.id === a.id);
      if (!comment) throw commentMissing();
      if (!comment.deleted) throw fail('validation', "That comment isn't deleted");
      comment.deleted = false;
      noteComment(comment, 'restored');
      return copy(wireComment(comment));
    },
  };
}
