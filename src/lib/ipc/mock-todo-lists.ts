/** The Todo mock's lists commands. */

import type {
  DeleteChoice,
  GroupBy,
  ListDeletion,
  LocalNow,
  SidebarView,
  TaskSort,
} from './bindings';
import { keyAfter, placeKey } from './mock-todo-order';
import { checkClock, copy, fail, validateEmoji, validateListName } from './mock-todo-rules';
import type { Handlers, StoredList, TodoState } from './mock-todo-state';

export function listsHandlers(s: TodoState): Handlers {
  const {
    all,
    find,
    findList,
    keysAround,
    listMissing,
    lists,
    live,
    nameTaken,
    neighbourKey,
    openDated,
    openIn,
    orderedLists,
    record,
    taken,
    view,
    wireList,
  } = s;
  return {
    todo_lists: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const p = view();
      const dated = openDated();
      const overdue = dated.filter((t) => (t.due_date as string) < local.today).length;
      const dueToday = dated.filter((t) => t.due_date === local.today).length;
      const sidebar: SidebarView = {
        inbox_count: openIn(null).length,
        today_count: overdue + dueToday,
        overdue_count: overdue,
        lists: orderedLists(p.lists_sort),
        lists_sort: p.lists_sort,
      };
      return copy(sidebar);
    },
    todo_list_reorder: (a) => {
      const list = findList(a.id);
      if (!list) throw listMissing();
      const around = keysAround(lists);
      const key = placeKey(
        neighbourKey(a.before, list.id, 'list'),
        neighbourKey(a.after, list.id, 'list'),
        around.before,
        around.following,
      );
      if (key !== null && key !== list.sort_key) {
        list.sort_key = key;
        list.updated_at = Date.now();
      }
      return copy(wireList(list));
    },
    todo_list_set_sort: (a) => {
      const list = findList(a.id);
      if (!list) throw listMissing();
      const sort = a.sort as TaskSort;
      if (list.task_sort !== sort) {
        list.task_sort = sort;
        list.updated_at = Date.now();
      }
      return copy(wireList(list));
    },
    todo_list_set_group: (a) => {
      const groupBy = a.groupBy as GroupBy;
      if (!['none', 'priority', 'due'].includes(groupBy)) {
        throw fail('validation', 'A List groups by Priority or Due date');
      }
      const list = findList(a.id);
      if (!list) throw listMissing();
      if (list.group_by !== groupBy) {
        list.group_by = groupBy;
        list.updated_at = Date.now();
      }
      return copy(wireList(list));
    },
    todo_list_create: (a) => {
      const name = validateListName(a.name as string);
      if (nameTaken(name)) throw taken(name);
      const last = lists.reduce<string | null>(
        (max, l) => (max === null || l.sort_key > max ? l.sort_key : max),
        null,
      );
      const now = Date.now();
      const list: StoredList = {
        id: crypto.randomUUID(),
        name,
        emoji: null,
        sort_key: keyAfter(last),
        task_sort: 'manual',
        group_by: 'none',
        created_at: now,
        updated_at: now,
      };
      lists.push(list);
      return copy(wireList(list));
    },
    todo_list_rename: (a) => {
      const name = validateListName(a.name as string);
      const list = findList(a.id);
      if (!list) throw listMissing();
      if (nameTaken(name, list.id)) throw taken(name);
      if (list.name !== name) {
        list.name = name;
        list.updated_at = Date.now();
      }
      return copy(wireList(list));
    },
    todo_list_set_emoji: (a) => {
      const emoji = validateEmoji((a.emoji as string | null | undefined) ?? null);
      const list = findList(a.id);
      if (!list) throw listMissing();
      if (list.emoji !== emoji) {
        list.emoji = emoji;
        list.updated_at = Date.now();
      }
      return copy(wireList(list));
    },
    todo_list_delete: (a) => {
      const list = findList(a.id);
      if (!list) throw listMissing();
      const choice = a.choice as DeleteChoice;
      let target: string | null = null;
      if (choice.kind === 'move_to_list') {
        if (choice.list_id === list.id) {
          throw fail('validation', 'Pick a different List to move them to');
        }
        if (!findList(choice.list_id)) throw listMissing();
        target = choice.list_id;
      }
      const now = Date.now();
      const deletion: ListDeletion = {
        list_id: list.id,
        deleted_task_ids: [],
        moved_task_ids: [],
      };
      for (const task of live().filter((t) => t.list_id === list.id)) {
        if (choice.kind === 'delete_tasks') {
          record(task, 'delete', { deletedAt: now });
          task.deleted = true;
          deletion.deleted_task_ids.push(task.id);
        } else {
          task.list_id = target;
          task.updated_at = now;
          record(task, 'move');
          deletion.moved_task_ids.push(task.id);
        }
      }
      list.deleted = true;
      list.updated_at = now;
      return copy(deletion);
    },
    todo_list_restore: (a) => {
      const deletion = a.deletion as ListDeletion;
      const list = lists.find((l) => l.id === deletion.list_id);
      if (!list) throw listMissing();
      if (!list.deleted) throw fail('validation', "That List isn't deleted");
      if (nameTaken(list.name)) throw taken(list.name);
      const now = Date.now();
      list.deleted = false;
      list.updated_at = now;
      for (const id of deletion.deleted_task_ids) {
        const task = all.find((t) => t.id === id);
        if (task) {
          task.deleted = false;
          record(task, 'restore');
        }
      }
      for (const id of deletion.moved_task_ids) {
        const task = find(id);
        if (task) {
          task.list_id = list.id;
          task.updated_at = now;
          record(task, 'move');
        }
      }
      return copy(wireList(list));
    },
  };
}
