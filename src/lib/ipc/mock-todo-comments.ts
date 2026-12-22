/** The Todo mock's comments commands. */

import { taskTimeline } from './mock-todo-activity';
import { copy, fail, validateBody } from './mock-todo-rules';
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
