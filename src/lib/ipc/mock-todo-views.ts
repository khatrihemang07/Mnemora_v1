/** The Todo mock's views commands. */

import type {
  AllView,
  DayCount,
  DoneInLists,
  DoneView,
  GroupBy,
  GroupKey,
  InboxDone,
  InboxView,
  ListView,
  LocalNow,
  Task,
  TaskGroup,
  TodayView,
  TodoCounts,
  UpcomingView,
} from './bindings';
import { compareTasks, groupTasks } from './mock-todo-arrange';
import {
  byDateThenDay,
  byKey,
  checkClock,
  copy,
  DAY_MS,
  epochDay,
  fail,
  inDay,
} from './mock-todo-rules';
import { searchTasks } from './mock-todo-search';
import type { Handlers, TodoState } from './mock-todo-state';

export function viewsHandlers(s: TodoState): Handlers {
  const {
    all,
    closedUnder,
    comments,
    find,
    findList,
    listMissing,
    live,
    liveLists,
    nestGroups,
    openDated,
    openIn,
    orderedLists,
    view,
    wire,
    wireComment,
    wireList,
  } = s;
  /** `list_done` in Rust: a List's closed Tasks (the Inbox's with `null`), split, each part bounded. */
  function listDone(
    listId: string | null,
    mode: DoneInLists,
    local: LocalNow,
    inTree: ReadonlySet<string>,
    limit = Number.POSITIVE_INFINITY,
  ): InboxDone {
    const all =
      mode === 'hidden'
        ? []
        : live()
            .filter(
              (t) =>
                !inTree.has(t.id) &&
                t.list_id === listId &&
                (t.state === 'done' || t.state === 'wont') &&
                t.closed_at !== null,
            )
            .sort(
              (x, y) =>
                (y.closed_at as number) - (x.closed_at as number) ||
                (y.sort_key < x.sort_key ? -1 : y.sort_key > x.sort_key ? 1 : 0),
            );
    const start = (epochDay(local.today) as number) * DAY_MS - local.offset_min * 60_000;
    const doneToday = (t: (typeof all)[number]) =>
      (t.closed_at as number) >= start && (t.closed_at as number) < start + DAY_MS;
    const shown = mode === 'shown' ? all : mode === 'today_shown' ? all.filter(doneToday) : [];
    const folded =
      mode === 'folded' ? all : mode === 'today_shown' ? all.filter((t) => !doneToday(t)) : [];
    return {
      done: {
        mode,
        shown: shown.slice(0, limit).map(wire),
        folded: folded.slice(0, limit).map(wire),
      },
      more_shown: shown.length > limit,
      more_folded: folded.length > limit,
    };
  }
  return {
    todo_inbox_done: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const inTree = new Set(closedUnder(openIn(null)).map((t) => t.id));
      return copy(listDone(null, view().done_in_lists, local, inTree, Number(a.limit)));
    },
    todo_inbox: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const p = view();
      const cmp = compareTasks(p.inbox_sort);
      const shown = openIn(null);
      const groups = groupTasks(
        [...shown, ...closedUnder(shown)].map(wire),
        p.group_inbox,
        { lists: liveLists().map(wireList), today: local.today },
        cmp,
      );
      const undated = live().filter(
        (t) => t.state === 'open' && t.list_id !== null && t.due_date === null,
      );
      const inLists = [...undated, ...closedUnder(undated)].map(wire).sort(cmp);
      if (inLists.length > 0) {
        groups.push({ key: { kind: 'no_date_in_list' }, adopt: [], tasks: inLists });
      }
      nestGroups(groups);
      const inbox: InboxView = { group_by: p.group_inbox, sort: p.inbox_sort, groups };
      return copy(inbox);
    },
    todo_done: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const before = (a.before as string | null | undefined) ?? null;
      if (before !== null && epochDay(before) === null) {
        throw fail('validation', 'Not a valid date');
      }
      const size = Math.min(Math.max(Number(a.days) || 1, 1), 60);
      const dayOf = (ms: number) =>
        new Date(ms + local.offset_min * 60_000).toISOString().slice(0, 10);
      const doneTasks = live().filter(
        (t) => (t.state === 'done' || t.state === 'wont') && t.closed_at !== null,
      );
      const found = [...new Set(doneTasks.map((t) => dayOf(t.closed_at as number)))]
        .filter((d) => before === null || d < before)
        .sort()
        .reverse();
      const kept = found.slice(0, size);
      const newestFirst = (x: Task, y: Task) =>
        (y.closed_at as number) - (x.closed_at as number) || (x.sort_key < y.sort_key ? 1 : -1);
      const view: DoneView = {
        days: kept.map((date) => ({
          date,
          tasks: doneTasks
            .filter((t) => dayOf(t.closed_at as number) === date)
            .sort(newestFirst)
            .map(wire),
        })),
        next_cursor: found.length > size ? (kept[kept.length - 1] ?? null) : null,
      };
      return copy(view);
    },
    todo_today: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const p = view();
      const dated = openDated();
      const overdue = dated.filter((t) => (t.due_date as string) < local.today).sort(byDateThenDay);
      const tasks = dated.filter((t) => t.due_date === local.today);
      const start = (epochDay(local.today) as number) * DAY_MS - local.offset_min * 60_000;
      const done = live()
        .filter(
          (t) =>
            t.state === 'done' &&
            t.closed_at !== null &&
            t.closed_at >= start &&
            t.closed_at < start + DAY_MS,
        )
        .sort((x, y) => (x.closed_at as number) - (y.closed_at as number) || byKey(x, y));
      // Priority groups only mean something when a Task has a Priority.
      const by: GroupBy =
        p.group_today === 'priority' && tasks.every((t) => t.priority === 4)
          ? 'none'
          : p.group_today;
      const today: GroupKey = { kind: 'day', date: local.today };
      const groups: TaskGroup[] =
        overdue.length > 0
          ? [{ key: { kind: 'overdue' }, adopt: [], tasks: overdue.map(wire) }]
          : [];
      const ctx = {
        lists: orderedLists(p.lists_sort).map((e) => e.list),
        today: local.today,
      };
      for (const group of groupTasks(tasks.map(wire), by, ctx, inDay)) {
        // Everything here is due today; the plain group is that day.
        groups.push({
          ...group,
          key: group.key.kind === 'plain' ? today : group.key,
          adopt: [today, ...group.adopt],
        });
      }
      const result: TodayView = {
        group_by: p.group_today,
        groups,
        done: done.map(wire),
        total: overdue.length + tasks.length + done.length,
      };
      return copy(result);
    },
    todo_counts: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const dated = openDated();
      const overdue = dated.filter((t) => (t.due_date as string) < local.today).length;
      const today = dated.filter((t) => t.due_date === local.today);
      const later = dated.filter((t) => (t.due_date as string) > local.today).sort(byDateThenDay);
      const counts: TodoCounts = {
        due_today: today.length,
        overdue,
        card: today.map(wire).sort(inDay).slice(0, 5),
        next: later[0] ? wire(later[0]) : null,
        any_tasks: all.length > 0,
      };
      return copy(counts);
    },
    todo_upcoming: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const p = view();
      const dated = openDated().sort(byDateThenDay);
      const overdue = dated.filter((t) => (t.due_date as string) < local.today);
      const ctx = {
        lists: orderedLists(p.lists_sort).map((e) => e.list),
        today: local.today,
      };
      const groups: TaskGroup[] =
        overdue.length > 0
          ? [{ key: { kind: 'overdue' }, adopt: [], tasks: overdue.map(wire) }]
          : [];
      groups.push(
        ...groupTasks(
          dated.filter((t) => (t.due_date as string) >= local.today).map(wire),
          p.group_upcoming,
          ctx,
          byDateThenDay,
        ),
      );
      const result: UpcomingView = { group_by: p.group_upcoming, groups };
      return copy(result);
    },
    todo_day_counts: (a) => {
      const from = a.from as string;
      const to = a.to as string;
      if (epochDay(from) === null || epochDay(to) === null) {
        throw fail('validation', 'Not a valid date');
      }
      if (from > to) throw fail('validation', 'The range ends before it starts');
      const counts = new Map<string, number>();
      for (const t of openDated()) {
        const day = t.due_date as string;
        if (day < from || day > to || t.id === a.exclude) continue;
        counts.set(day, (counts.get(day) ?? 0) + 1);
      }
      const out: DayCount[] = [...counts]
        .sort(([x], [y]) => (x < y ? -1 : 1))
        .map(([date, count]) => ({ date, count }));
      return copy(out);
    },
    todo_list: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const list = findList(a.id);
      if (!list) throw listMissing();
      const p = view();
      const shown = openIn(list.id);
      const under = closedUnder(shown);
      const underIds = new Set(under.map((t) => t.id));
      const groups = groupTasks(
        [...shown, ...under].map(wire),
        list.group_by,
        { lists: [], today: local.today },
        compareTasks(list.task_sort),
      ).map((g) => ({
        ...g,
        // Adding inside a List group keeps the Task in this List.
        adopt: [{ kind: 'list', list_id: list.id } as GroupKey, ...g.adopt],
      }));
      nestGroups(groups);
      const { done } = listDone(list.id, p.done_in_lists, local, underIds);
      const result: ListView = { list: wireList(list), groups, done };
      return copy(result);
    },
    todo_all: (a) => {
      const local = a.local as LocalNow;
      checkClock(local);
      const p = view();
      const ordered = orderedLists(p.lists_sort).map((e) => e.list);
      const tasks = [
        ...openIn(null),
        ...live().filter((t) => t.state === 'open' && t.list_id !== null),
      ];
      const result: AllView = {
        group_by: p.group_all,
        groups: nestGroups(
          groupTasks(
            [...tasks, ...closedUnder(tasks)].map(wire),
            p.group_all,
            { lists: ordered, today: local.today },
            compareTasks('manual'),
          ),
        ).filter((g) => g.tasks.length > 0),
      };
      return copy(result);
    },
    todo_search: (a) => {
      return searchTasks(
        live().map(wire),
        comments.filter((c) => !c.deleted && find(c.task_id)).map(wireComment),
        a.query as string,
      );
    },
  };
}
