/**
 * The Activity page's commands for the browser mock (`activity_page`, `activity_item`,
 * `activity_options`, `activity_summary`, `activity_days`). It keeps a list of rows, a sample week like
 * docs/design/activity-prototype.html shows, and answers the four commands the way
 * crates/core/src/activity (engine, page, view, options, summary) does: newest first, local days,
 * a cursor on the last row's place, hidden kinds left out unless named, Undo netted, each row with
 * its kind's label and the rest of its line as detail. `apply` makes rows from the steps of
 * fixtures/activity-rules.json, which the Rust command tests run too
 * (src-tauri/src/activity_tests.rs, ADR 0009): change a rule in Rust and mock-activity.test.ts
 * fails until this follows. Dev only.
 */
import type {
  ActivityDay,
  ActivityDayCount,
  ActivityKind,
  ActivityOptions,
  ActivityQuery,
  ActivityRowView,
  ActivitySummary,
  ActivityTimeline,
  Clash,
  ItemRef,
  RecordRef,
  Status,
  UndoResult,
} from './bindings';

const COMMANDS = [
  'activity_page',
  'activity_days',
  'activity_item',
  'activity_options',
  'activity_summary',
  'activity_undo',
  'activity_use_instead',
  'activity_undone',
];

const MIN = 60_000;
const FAR_FUTURE = 4_102_444_800_000;
const MAX_PAGE = 200;
/** Today's sample rows run 08:20 to 10:15: kept behind now, one minute apart per hour of the day. */
const MINUTES_AHEAD = 11;

export const ME = 'mock-me';
const ME_NAME = 'Alex’s MacBook Pro';
const PIXEL = 'mock-pixel';
const PIXEL_NAME = 'Pixel 8 (simulated)';
const NAMES: Record<string, string> = { [ME]: ME_NAME, [PIXEL]: PIXEL_NAME };

const kind = (module: string, name: string, label: string, hidden = false): ActivityKind => ({
  module,
  kind: name,
  label,
  hidden,
});

/** Every kind of the prototype, by Module. Sync's three sit under each Module a Conflict can be about, as Rust lists them. */
export const KINDS: ActivityKind[] = [
  kind('journal', 'written', 'Written'),
  kind('journal', 'edited', 'Edited'),
  kind('journal', 'moved', 'Moved'),
  kind('journal', 'deleted', 'Deleted'),
  kind('journal', 'restored', 'Restored'),
  kind('todo', 'created', 'Created'),
  kind('todo', 'edited', 'Edited'),
  kind('todo', 'done', 'Done'),
  kind('todo', 'wont', 'Won’t do'),
  kind('todo', 'skipped', 'Skipped'),
  kind('todo', 'reopened', 'Reopened'),
  kind('todo', 'moved', 'Moved'),
  kind('todo', 'due', 'Due date'),
  kind('todo', 'priority', 'Priority'),
  kind('todo', 'repeat', 'Repeat'),
  kind('todo', 'commented', 'Commented'),
  kind('todo', 'comment_edited', 'Comment edited'),
  kind('todo', 'comment_deleted', 'Comment deleted'),
  kind('todo', 'deleted', 'Deleted'),
  kind('todo', 'restored', 'Restored'),
  kind('todo', 'subtask_added', 'Sub-task added'),
  kind('todo', 'subtask_moved', 'Sub-task moved'),
  kind('todo', 'reordered', 'Reordered', true),
  kind('todo', 'list_created', 'List created'),
  kind('todo', 'list_renamed', 'List renamed'),
  kind('todo', 'list_merged', 'List merged'),
  kind('todo', 'list_deleted', 'List deleted'),
  kind('todo', 'list_restored', 'List restored'),
  kind('ai', 'asked', 'Asked'),
  kind('ai', 'conversation_renamed', 'Renamed'),
  kind('ai', 'conversation_deleted', 'Deleted'),
  kind('ai', 'branched', 'Branched'),
  kind('ai', 'saved_question_added', 'Saved a question'),
  kind('ai', 'saved_question_edited', 'Edited a saved question'),
  kind('ai', 'saved_question_removed', 'Removed a saved question'),
  kind('settings', 'settings', 'Setting changed', true),
  ...['journal', 'todo', 'ai', 'settings'].flatMap((module) => [
    kind(module, 'conflict', 'Conflict'),
    kind(module, 'conflict_resolved', 'Conflict resolved'),
    kind(module, 'auto_resolved', 'Resolved automatically'),
  ]),
];

const MODULES = ['journal', 'todo', 'ai', 'settings'];

/** The kinds that show only when named, as `module:kind`. */
const HIDDEN = new Set(KINDS.filter((k) => k.hidden).map((k) => `${k.module}:${k.kind}`));

/** Whether a query's `kind` names the row's: `done` in every Module, `todo:done` in one (the Rust engine's rule). */
function namesKind(named: string, row: Pick<ActivityRowView, 'kind' | 'item'>): boolean {
  const at = named.indexOf(':');
  return at < 0
    ? named === row.kind
    : named.slice(0, at) === row.item.module && named.slice(at + 1) === row.kind;
}

/** The text the Home card's sentence uses for a Module and kind of row. */
const PHRASES: [string, string, string, string][] = [
  ['journal', 'written', '{} Entry written', '{} Entries written'],
  ['todo', 'done', '{} Task done', '{} Tasks done'],
  ['todo', 'created', '{} added', '{} added'],
  ['ai', 'asked', '{} question asked', '{} questions asked'],
];

/** What a kind of a Module's rows is called, or its name spaced out (Rust `Activity::label_of`). */
export function labelOf(module: string, name: string): string {
  return (
    KINDS.find((k) => k.module === module && k.kind === name)?.label ?? name.replaceAll('_', ' ')
  );
}

/** The part of a line after its kind's label, or all of it (Rust `view::detail_of`). */
export function detailOf(label: string, line: string): string {
  return line.toLowerCase().startsWith(label.toLowerCase())
    ? line.slice(label.length).replace(/^[\s·:]+/, '')
    : line;
}

/** The kinds of a Task or Entry that have an Undo (the Rust Reverters' lists). */
const UNDOABLE: Record<string, string[]> = {
  todo: [
    'created',
    'edited',
    'done',
    'wont',
    'reopened',
    'moved',
    'due',
    'priority',
    'repeat',
    'deleted',
    'restored',
  ],
  journal: ['written', 'edited', 'moved', 'deleted', 'restored'],
};

/** What undoing a row of a kind does to its item's standing: a creation deletes, a delete restores. */
const UNDOING: Record<string, { kind: string; status: Status } | undefined> = {
  // As in Rust, undoing a close writes a Reopened row (not a second Done) and the reverse.
  done: { kind: 'reopened', status: 'open' },
  wont: { kind: 'reopened', status: 'open' },
  reopened: { kind: 'done', status: 'done' },
  created: { kind: 'deleted', status: 'deleted' },
  written: { kind: 'deleted', status: 'none' },
  deleted: { kind: 'restored', status: 'open' },
  restored: { kind: 'deleted', status: 'deleted' },
};

/** A row the mock holds: what the page shows, with its place in the log. */
interface Held extends ActivityRowView {
  /** Within one millisecond. */
  counter: number;
  seq: number;
}

/** One step of fixtures/activity-rules.json. */
export interface Step {
  at: string;
  op:
    | 'task_create'
    | 'task_done'
    | 'task_reopen'
    | 'task_reorder'
    | 'task_delete'
    | 'task_set_due'
    | 'undo'
    | 'entry_write'
    | 'setting_save'
    | 'saved_question_add';
  title?: string;
  task?: number;
  before_task?: number;
  undo?: boolean;
  /** For `task_create`: its Due date. */
  due?: string;
  /** For `undo`: the row to undo, as `title: kind`, and which of the matching ones (oldest first). */
  of?: string;
  nth?: number;
  date?: string;
  text?: string;
  key?: string;
  value?: string;
}

const pad = (n: number, width: number) => String(n).padStart(width, '0');

/** What a cursor is made of, as Rust's `Cursor::encode` writes it: it sorts as text the way rows sort. */
function keyOf(at: number, ms: number, counter: number, device: string, seq: number): string {
  return `${pad(at, 15)}.${pad(ms, 15)}.${pad(counter, 10)}.${device}.${pad(seq, 12)}`;
}

/** The local day (`YYYY-MM-DD`) of an instant in a zone, or null for a zone that is not known. */
export function dayIn(ms: number, zone: string): string | null {
  try {
    return new Intl.DateTimeFormat('en-CA', {
      timeZone: zone,
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
    }).format(new Date(ms));
  } catch {
    return null;
  }
}

/** The instant a local day starts in a zone: found by stepping from UTC midnight, which is exact for whole-minute offsets. */
export function dayStart(day: string, zone: string): number | null {
  const [y, m, d] = day.split('-').map(Number);
  if (!y || !m || !d) return null;
  const utc = Date.UTC(y, m - 1, d);
  const guess = utc - 14 * 60 * MIN;
  // Walk forward until the zone reads `day`, then back to the minute it began.
  for (let i = 0; i < 2 * 28 * 60 + 60; i += 30) {
    const at = guess + i * MIN;
    const read = dayIn(at, zone);
    if (read === null) return null;
    if (read === day) {
      let start = at;
      while (dayIn(start - MIN, zone) === day) start -= MIN;
      return start;
    }
  }
  return null;
}

const weekdayOf = (day: string): string =>
  ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'][new Date(`${day}T00:00:00Z`).getUTCDay()] ?? '';

/** Whether an Undo that has not itself been undone names `record` (Rust's `standing_undo`). */
function standsUndone(rows: Held[], record: RecordRef): boolean {
  return rows.some(
    (r) =>
      r.undoes?.device === record.device &&
      r.undoes?.seq === record.seq &&
      !standsUndone(rows, r.record),
  );
}

function plain(rows: Held[]): ActivityRowView[] {
  return rows.map(({ counter: _c, seq: _s, ...row }) => ({
    ...row,
    undone: row.undoable && standsUndone(rows, row.record),
  }));
}

/** The browser mock of the Activity page's commands. */
export function createActivityRowsMock(options: { sample?: boolean; now?: () => number } = {}) {
  const now = options.now ?? (() => Date.now());
  let rows: Held[] = [];
  let seq = 0;
  let tasks = 0;
  /** Task item ids by the step index that made them. */
  const created: ItemRef[] = [];
  const titles = new Map<string, string>();
  const onchange: { current: () => void } = { current: () => {} };
  /** The Due date each Task holds now, and what each Due-date row changed: enough to find a clash. */
  const dues = new Map<string, string | null>();
  const dueChanges = new Map<number, { before: string | null; after: string | null }>();

  function add(
    at: number,
    item: ItemRef,
    kindName: string,
    line: string,
    rest: Partial<ActivityRowView> = {},
  ): Held {
    const device = rest.device_id ?? ME;
    seq += 1;
    const label = labelOf(item.module, kindName);
    const row: Held = {
      key: keyOf(at, at, 0, device, seq),
      item,
      kind: kindName,
      label,
      detail: detailOf(label, line),
      at,
      line,
      excerpt: null,
      title: titles.get(item.id) ?? item.id,
      date: null,
      status: 'none',
      device_id: device,
      device: NAMES[device] ?? 'Another device',
      this_device: device === ME,
      existed: false,
      source: null,
      origin: null,
      record: { device, seq },
      undoable: false,
      undone: false,
      undoes: null,
      clashes: [],
      link: null,
      conflict: null,
      ...rest,
      counter: 0,
      seq,
    };
    // Content of a Task or Entry has an Undo, unless the app made it itself.
    row.undoable =
      rest.undoable ??
      (row.source !== 'automatic' &&
        !row.existed &&
        (UNDOABLE[item.module]?.includes(kindName) ?? false));
    rows.push(row);
    return row;
  }

  const taskItem = (n: number): ItemRef => created[n] as ItemRef;

  /** Makes a row of the fixtures' steps, with the labels Rust gives them. */
  function apply(step: Step): void {
    const at = Date.parse(`${step.at.replace(' ', 'T')}:00Z`);
    const label = (name: string) =>
      KINDS.find((k) => k.module === 'todo' && k.kind === name)?.label;
    const forTask = (name: string, status: Status = 'open') => {
      const item = taskItem(step.task as number);
      add(at, item, name, label(name) ?? name, { status });
      for (const row of rows) if (row.item.id === item.id) row.status = status;
    };
    switch (step.op) {
      case 'task_create': {
        const item: ItemRef = { module: 'todo', entity: 'task', id: `mock-task-${++tasks}` };
        created.push(item);
        titles.set(item.id, step.title as string);
        dues.set(item.id, step.due ?? null);
        add(at, item, 'created', 'Created', { status: 'open', link: linkOf(item) });
        break;
      }
      case 'task_set_due': {
        const item = taskItem(step.task as number);
        const before = dues.get(item.id) ?? null;
        dues.set(item.id, step.date ?? null);
        const row = add(at, item, 'due', 'Due date', { status: 'open', link: linkOf(item) });
        dueChanges.set(row.seq, { before, after: step.date ?? null });
        break;
      }
      case 'undo': {
        const wanted = rows.filter((r) => `${r.title}: ${r.kind}` === step.of);
        const row = wanted[step.nth ?? 0];
        if (!row) throw validation(`No row ${step.of}`);
        undo(row.record, at);
        break;
      }
      case 'task_done':
        forTask('done', 'done');
        break;
      case 'task_reopen': {
        const item = taskItem(step.task as number);
        if (step.undo) {
          // A toast Undo cancels the latest change of the item: both rows disappear.
          const last = [...rows].reverse().find((r) => r.item.id === item.id);
          if (last) rows = rows.filter((r) => r !== last);
          for (const row of rows) if (row.item.id === item.id) row.status = 'open';
        } else forTask('reopened');
        break;
      }
      case 'task_reorder':
        forTask('reordered');
        break;
      case 'task_delete':
        forTask('deleted', 'deleted');
        break;
      case 'entry_write': {
        const item: ItemRef = {
          module: 'journal',
          entity: 'entry',
          id: `mock-entry-${rows.length + 1}`,
        };
        titles.set(item.id, step.text as string);
        add(at, item, 'written', 'Written', { date: step.date ?? null });
        break;
      }
      case 'setting_save': {
        // Rust words a Preference ("Week starts on Sunday"); the fixtures use the one it knows best.
        const item: ItemRef = {
          module: 'settings',
          entity: 'setting',
          id: step.key as string,
        };
        titles.set(item.id, 'Week starts on');
        add(at, item, 'settings', `Week starts on ${step.value === 'sun' ? 'Sunday' : 'Monday'}`);
        break;
      }
      case 'saved_question_add': {
        const item: ItemRef = {
          module: 'ai',
          entity: 'saved_question',
          id: `mock-saved-${rows.length + 1}`,
        };
        titles.set(item.id, step.text as string);
        add(at, item, 'saved_question_added', 'Saved a question', { link: 'mnemora://ai' });
        break;
      }
    }
  }

  function itemOf(query: ActivityQuery): ItemRef | null {
    return query.item ?? null;
  }

  /** The rows a query keeps, newest first. */
  function matching(query: ActivityQuery, zone: string): Held[] | null {
    let from = 0;
    let to = FAR_FUTURE;
    if (query.from) {
      const start = dayStart(query.from, zone);
      if (start === null) return null;
      from = start;
    }
    if (query.to) {
      const next = new Date(`${query.to}T00:00:00Z`);
      next.setUTCDate(next.getUTCDate() + 1);
      const end = dayStart(next.toISOString().slice(0, 10), zone);
      if (end === null) return null;
      to = end;
    }
    const terms = (query.words ?? '').toLowerCase().split(/\s+/).filter(Boolean);
    const item = itemOf(query);
    const kinds = query.kinds ?? null;
    return rows
      .filter((r) => r.at >= from && r.at < to)
      .filter((r) => !query.modules?.length || query.modules.includes(r.item.module))
      .filter((r) =>
        kinds ? kinds.some((k) => namesKind(k, r)) : !HIDDEN.has(`${r.item.module}:${r.kind}`),
      )
      .filter((r) => !query.devices?.length || query.devices.includes(r.device_id))
      .filter((r) => !query.by_ai || r.source === 'ai')
      .filter((r) => !item || (r.item.id === item.id && r.item.module === item.module))
      .filter((r) => {
        const text = `${r.line} ${r.excerpt ?? ''} ${r.title}`.toLowerCase();
        return terms.every((t) => text.includes(t));
      })
      .sort((a, b) => (a.key < b.key ? 1 : -1));
  }

  function page(args: {
    query?: ActivityQuery;
    cursor?: string | null;
    limit?: number;
    zone?: string;
  }): ActivityTimeline {
    const zone = args.zone ?? 'UTC';
    const found = matching(args.query ?? {}, zone);
    if (found === null) throw validation('The days could not be read in this time zone.');
    if (args.cursor != null && !/^\d{15}\.\d{15}\.\d{10}\..+\.\d{12}$/.test(args.cursor))
      throw validation('That page is not known.');
    const after =
      args.cursor == null ? found : found.filter((r) => r.key < (args.cursor as string));
    const limit = Math.min(Math.max(args.limit ?? 50, 1), MAX_PAGE);
    const shown = after.slice(0, limit);
    const days: ActivityDay[] = [];
    for (const row of plain(shown)) {
      const date = dayIn(row.at, zone);
      if (date === null) continue;
      const last = days[days.length - 1];
      if (last && last.date === date) last.rows.push(row);
      else days.push({ date, weekday: weekdayOf(date), rows: [row] });
    }
    return {
      days,
      next: after.length > limit ? (shown[shown.length - 1]?.key ?? null) : null,
      top: args.cursor == null ? (shown[0]?.key ?? null) : null,
    };
  }

  /** The days the query keeps rows on, oldest first, with how many: the calendar's dots. */
  function dayCounts(query: ActivityQuery, zone: string): ActivityDayCount[] {
    const counts = new Map<string, number>();
    for (const r of matching(query, zone) ?? []) {
      const date = dayIn(r.at, zone);
      if (date) counts.set(date, (counts.get(date) ?? 0) + 1);
    }
    return [...counts]
      .map(([date, count]) => ({ date, count }))
      .sort((a, b) => (a.date < b.date ? -1 : 1));
  }

  function summary(zone: string, today: string): ActivitySummary {
    // As in Rust: what was undone (and not done again) and the Undo rows themselves are left out.
    const todays = rows.filter(
      (r) =>
        dayIn(r.at, zone) === today &&
        !HIDDEN.has(`${r.item.module}:${r.kind}`) &&
        r.source !== 'undo' &&
        !(r.undoable && standsUndone(rows, r.record)),
    );
    const parts: string[] = [];
    for (const [module, name, one, many] of PHRASES) {
      const n = todays.filter((r) => r.item.module === module && r.kind === name).length;
      if (n > 0) parts.push((n === 1 ? one : many).replace('{}', String(n)));
    }
    return { sentence: `Today so far: ${parts.length ? `${parts.join(', ')}.` : 'nothing yet.'}` };
  }

  function optionsOf(): ActivityOptions {
    return {
      modules: MODULES,
      kinds: KINDS,
      devices: [
        { id: ME, name: ME_NAME, this_device: true },
        { id: PIXEL, name: PIXEL_NAME, this_device: false },
      ],
    };
  }

  /** A row for something just done on this device: the browser's counterpart of using the app. */
  function addNow(
    title = 'Buy oat milk',
    kindName = 'done',
    id?: string,
    source: ActivityRowView['source'] = null,
    origin: string | null = source === 'ai' ? 'run/mock-conversation/mock-run' : null,
  ): RecordRef {
    const item: ItemRef = { module: 'todo', entity: 'task', id: id ?? `mock-live-${++tasks}` };
    titles.set(item.id, title);
    const made = add(
      now(),
      item,
      kindName,
      KINDS.find((k) => k.kind === kindName)?.label ?? kindName,
      {
        status: kindName === 'created' || kindName === 'reopened' ? 'open' : 'done',
        link: linkOf(item),
        source,
        origin,
      },
    );
    onchange.current();
    return made.record;
  }

  /** The next Undo reports a clash on `field`: a later change's value `replaced` was put back over. */
  let armed: Clash | null = null;

  /** The row of a record, or the error Rust gives for one that is gone. */
  function rowOf(record: RecordRef): Held {
    const found = rows.find(
      (r) => r.record.device === record.device && r.record.seq === record.seq,
    );
    if (!found)
      throw { code: 'not_found', message: 'That change is no longer in the log.', details: null };
    return found;
  }

  /** The Undo row that stands for `record`: the newest naming it that has not been undone itself. */
  function standing(record: RecordRef): Held | undefined {
    return rows
      .filter((r) => r.undoes?.device === record.device && r.undoes?.seq === record.seq)
      .reverse()
      .find((r) => standing(r.record) === undefined);
  }

  /**
   * `activity_undo`, simply: a new row of the same kind, marked `undo` and naming the row it put
   * back; a creation is deleted and a delete restored. The mock holds no values except a Task's
   * Due date, so a clash is only found there (or armed with `armClash`); the Rust command finds
   * them in every field (see fixtures/undo-rules.json and activity_undo_tests.rs).
   */
  function undo(record: RecordRef, at: number = now()): UndoResult {
    const target = rowOf(record);
    if (!target.undoable) throw validation('That change cannot be undone.');
    if (standing(record)) {
      throw validation('That change is already undone. Undo the Undo to bring it back.');
    }
    const turns = UNDOING[target.kind];
    const laterRows = rows.some((r) => r.item.id === target.item.id && r.seq > target.seq);
    const kindName = turns?.kind ?? target.kind;
    const reversed = turns ? labelOf(target.item.module, kindName) : reverse(target.line);
    let clash = armed;
    armed = null;
    // A Due-date row put back over a later change of the date reports it (newest wins).
    const change = dueChanges.get(target.seq);
    if (change) {
      const current = dues.get(target.item.id) ?? null;
      if (!clash && current !== change.after) {
        clash = {
          field: 'due_date',
          replaced: current ?? 'none',
          put_back: change.before ?? 'none',
        };
      }
      dues.set(target.item.id, change.before);
    }
    const made = add(at, target.item, kindName, reversed, {
      clashes: clash ? [clash] : [],
      status: turns?.status ?? target.status,
      link: target.link,
      title: target.title,
      source: 'undo',
      origin: `${record.device}/${record.seq}`,
      undoes: record,
      date: target.date,
    });
    if (turns) for (const r of rows) if (r.item.id === target.item.id) r.status = turns.status;
    onchange.current();
    return {
      summary: `Undid ${target.line}`,
      clashes: clash ? [clash] : [],
      had_later_edits: target.kind === 'created' && laterRows,
      new_record: made.record,
    };
  }

  if (options.sample) seedSample(add, titles, now);

  return {
    onchange,
    get rows() {
      return plain(rows);
    },
    handles: (cmd: string) => COMMANDS.includes(cmd),
    /** Whether the mock holds rows of its own about the item (the sample week's). */
    has: (item: ItemRef) =>
      rows.some((r) => r.item.id === item.id && r.item.module === item.module),
    handle(cmd: string, a: Record<string, unknown>) {
      switch (cmd) {
        case 'activity_page':
          return page(a as Parameters<typeof page>[0]);
        case 'activity_days':
          return dayCounts(a.query as ActivityQuery, String(a.zone ?? 'UTC'));
        case 'activity_item':
          return page({
            query: { item: a.item as ItemRef },
            cursor: (a.cursor as string | null) ?? null,
            limit: a.limit as number,
            zone: a.zone as string,
          });
        case 'activity_options':
          return optionsOf();
        case 'activity_undo':
          return undo(a.record as RecordRef);
        case 'activity_undone':
          return (a.records as RecordRef[]).flatMap((record) => {
            const by = standing(record);
            return by ? [{ record, by: by.record }] : [];
          });
        case 'activity_use_instead': {
          // Uses what the Undo replaced: the mock has none, so it reads as a change of its own.
          if (!Array.isArray(a.fields) || a.fields.length === 0) {
            throw validation('That field has nothing to put back.');
          }
          const target = rowOf(a.undo as RecordRef);
          if (target.source !== 'undo') throw validation('That is not an Undo.');
          const made = add(now(), target.item, target.kind, target.line, {
            status: target.status,
            link: target.link,
            title: target.title,
          });
          onchange.current();
          return {
            summary: `Used what was there instead of ${target.line}`,
            clashes: [],
            had_later_edits: false,
            new_record: made.record,
          } satisfies UndoResult;
        }
        default:
          return summary(String(a.zone ?? 'UTC'), String(a.today ?? ''));
      }
    },
    apply,
    page,
    addNow,
    /** Makes the next Undo report a clash: `field` held `replaced` set by a later change. */
    armClash(field = 'due_date', replaced = 'Fri 20 Dec', putBack = 'Mon 16 Dec'): void {
      armed = { field, replaced, put_back: putBack };
    },
    /** The item was restored (from the History panel): its rows read open again and a Restored row is added. */
    restored(item: ItemRef): void {
      for (const row of rows) if (row.item.id === item.id) row.status = 'open';
      add(now(), item, 'restored', 'Restored', { status: 'open', link: linkOf(item) });
      onchange.current();
    },
    reset() {
      rows = [];
    },
    /** The item the n-th created Task is, for a fixture's `item: {task: n}`. */
    task: taskItem,
  };
}

const linkOf = (item: ItemRef): string => `mnemora://todo?view=all&task=${item.id}`;

/** "Fri → Mon" read the other way round; any other line is kept. */
function reverse(line: string): string {
  const at = line.indexOf(' → ');
  if (at < 0) return line;
  const head = line.slice(0, at);
  const lead = Math.max(head.lastIndexOf(' · '), -1) + (head.includes(' · ') ? 3 : 0);
  return `${head.slice(0, lead)}${line.slice(at + 3)} → ${head.slice(lead)}`;
}

function validation(message: string) {
  return { code: 'validation', message, details: null };
}

/** The prototype's sample week, relative to today in the browser's own zone. */
function seedSample(
  add: (
    at: number,
    item: ItemRef,
    kind: string,
    line: string,
    rest?: Partial<ActivityRowView>,
  ) => Held,
  titles: Map<string, string>,
  now: () => number,
): void {
  const today = new Date(now());
  const at = (daysAgo: number, time: string) => {
    const [h = 0, m = 0] = time.split(':').map(Number);
    const wanted = new Date(
      today.getFullYear(),
      today.getMonth(),
      today.getDate() - daysAgo,
      h,
      m,
    ).getTime();
    // Nothing is made in the future: before 10:15 the rows of today sit a minute apart behind now.
    return daysAgo === 0 ? Math.min(wanted, now() - (MINUTES_AHEAD - h) * MIN) : wanted;
  };
  const todo = (id: string, title: string): ItemRef => {
    titles.set(id, title);
    return { module: 'todo', entity: 'task', id };
  };
  const list = (id: string, title: string): ItemRef => {
    titles.set(id, title);
    return { module: 'todo', entity: 'list', id };
  };
  const entry = (id: string, title: string): ItemRef => {
    titles.set(id, title);
    return { module: 'journal', entity: 'entry', id };
  };
  const ai = (id: string, title: string): ItemRef => {
    titles.set(id, title);
    return { module: 'ai', entity: 'conversation', id };
  };
  const water = todo('i-water', 'Water plants');
  const hdfc = todo('i-hdfc', 'Call HDFC about card');
  const rent = todo('i-rent', 'Pay rent');
  const hike = todo('i-hike', 'Plan weekend hike');
  const wed1 = entry('e-wed1', 'Slept badly, lunch with Anika…');
  const open = (id: string) => ({ link: linkOf(todo(id, titles.get(id) ?? id)) });
  const t = (item: ItemRef) => ({ link: linkOf(item) });

  add(at(120, '16:12'), todo('i-pass', 'Renew passport'), 'created', 'Created · in Inbox', {
    status: 'done',
    existed: true,
    ...open('i-pass'),
  });
  add(
    at(3, '21:40'),
    entry('e-mon2', 'First cold morning, the radiator finally…'),
    'written',
    'Written · 95 words',
    {
      excerpt: 'First cold morning, the radiator finally…',
      date: dayOf(at(3, '21:40')),
      device_id: PIXEL,
    },
  );
  add(at(3, '18:00'), rent, 'created', 'Created · in Home · due Thu 3 Dec', {
    status: 'open',
    ...t(rent),
  });
  add(
    at(3, '10:00'),
    ai('q-over', 'What is overdue?'),
    'saved_question_added',
    'Saved a question',
    { link: 'mnemora://ai' },
  );
  add(at(2, '08:05'), water, 'skipped', 'Skipped · for Tue 1 Dec · next Thu 3 Dec', {
    status: 'open',
    device_id: PIXEL,
    ...t(water),
  });
  add(
    at(2, '09:15'),
    entry('e-mon', 'Entry on Mon 30 Nov'),
    'moved',
    'Moved · Tue 1 Dec → Mon 30 Nov',
    { date: dayOf(at(4, '09:00')) },
  );
  add(
    at(2, '12:30'),
    ai('c-rev', 'Week review'),
    'conversation_renamed',
    'Renamed · Summarise my last 7 days → Week review',
    { link: 'mnemora://ai?conversation=c-rev' },
  );
  add(
    at(2, '17:20'),
    list('l-err', '🛒 Errands'),
    'list_renamed',
    'List renamed · Errands → 🛒 Errands',
  );
  add(at(2, '19:00'), todo('i-pass2', 'Renew passport'), 'done', 'Done · in Home', {
    status: 'done',
    device_id: PIXEL,
    ...open('i-pass2'),
  });
  add(at(1, '08:50'), wed1, 'written', 'Written · 180 words', {
    excerpt: 'Slept badly, lunch with Anika…',
    date: dayOf(at(1, '08:50')),
  });
  add(at(1, '09:10'), hdfc, 'created', 'Created · as ‘Call bank’ · in Inbox · due Thu 3 Dec', {
    status: 'open',
    device_id: PIXEL,
    ...t(hdfc),
  });
  add(at(1, '11:00'), hdfc, 'moved', 'Moved · Inbox → Work', t(hdfc));
  add(at(1, '11:00'), hdfc, 'due', 'Due · Thu 3 Dec → Fri 4 Dec', t(hdfc));
  add(at(1, '11:01'), hdfc, 'priority', 'Priority · P4 → P1', t(hdfc));
  add(at(1, '12:00'), wed1, 'edited', 'Edited · +40 words', {
    excerpt: '…lunch with Anika at the new place…',
    date: dayOf(at(1, '12:00')),
  });
  add(at(1, '13:00'), hdfc, 'commented', 'Commented', {
    excerpt: 'Called at 3, they need the old card number and a copy of ID…',
    ...t(hdfc),
  });
  add(at(1, '14:02'), hdfc, 'edited', 'Edited · Title: Call bank → Call HDFC about card', t(hdfc));
  // The Sync mock's open Conflict of the Task "Plan weekend hike" (mock-sync-conflicts.ts).
  add(at(2, '10:30'), hike, 'created', 'Created · in Inbox', { status: 'open', ...t(hike) });
  add(at(1, '14:05'), hike, 'conflict', 'Notes edited on both devices · waiting for you', {
    ...t(hike),
    conflict: 'mock-conflict-notes',
  });
  add(
    at(1, '14:30'),
    rent,
    'conflict_resolved',
    'Conflict resolved · Notes: kept Phone’s text',
    t(rent),
  );
  add(at(2, '14:20'), ai('c-old', 'Old brainstorm'), 'conversation_deleted', 'Deleted', {
    status: 'deleted',
  });
  add(
    at(0, '09:50'),
    ai('c-branch', 'Week review, shorter'),
    'branched',
    'Branched · from Week review',
    {
      link: 'mnemora://ai?conversation=c-branch',
    },
  );
  add(
    at(1, '14:06'),
    rent,
    'auto_resolved',
    'Due date: kept Fri 4 Dec (Phone), replaced Thu 3 Dec (Mac)',
    t(rent),
  );
  add(at(1, '15:20'), water, 'reordered', 'Reordered · moved up in Today', t(water));
  add(
    at(1, '16:00'),
    { module: 'settings', entity: 'setting', id: 'core.week_start' },
    'settings',
    'Week starts on Monday',
    { title: 'Week starts on' },
  );
  add(at(1, '18:30'), todo('i-gym', 'Old gym plan'), 'deleted', 'Deleted · from Home', {
    status: 'deleted',
  });
  add(at(1, '19:40'), ai('c-put', 'Which tasks did I put off?'), 'asked', 'Asked · Stopped', {
    excerpt: 'Which tasks did I put off?',
    link: 'mnemora://ai?conversation=c-put',
  });
  add(at(1, '21:10'), wed1, 'edited', 'Edited · +12 words', {
    excerpt: '…going to bed early tonight…',
    device_id: PIXEL,
    date: dayOf(at(1, '21:10')),
  });
  add(at(0, '08:20'), todo('i-milk', 'Buy oat milk'), 'created', 'Created · in 🛒 Errands', {
    status: 'open',
    device_id: PIXEL,
    ...open('i-milk'),
  });
  add(at(0, '09:05'), ai('c-week', 'What did I do this week?'), 'asked', 'Asked · Answered', {
    excerpt: 'What did I do this week?',
    link: 'mnemora://ai?conversation=c-week',
  });
  add(at(0, '09:40'), water, 'done', 'Done · for Thu 3 Dec · next Sat 5 Dec', {
    status: 'open',
    device_id: PIXEL,
    ...t(water),
  });
  add(
    at(0, '10:15'),
    entry('e-wed2', 'Quiet start: dinner with Ravi last night…'),
    'written',
    'Written · 60 words',
    { excerpt: 'Quiet start: dinner with Ravi last night…', date: dayOf(at(0, '10:15')) },
  );
}

/** The local `YYYY-MM-DD` of an instant. */
function dayOf(ms: number): string {
  const d = new Date(ms);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1, 2)}-${pad(d.getDate(), 2)}`;
}
