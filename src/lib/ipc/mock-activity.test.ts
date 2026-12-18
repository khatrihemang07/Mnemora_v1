/**
 * Runs the shared rule fixtures (fixtures/activity-rules.json) against the browser mock. The Rust
 * commands run the same file in src-tauri/src/activity_tests.rs, so the mock cannot drift from them
 * (ADR 0009). Keep `run` in step with `run_rule_case` there.
 */
import { describe, expect, it } from 'vitest';
import type { ActivityQuery, ActivityTimeline, UndoResult } from './bindings';
import rules from './fixtures/activity-rules.json';
import undoRules from './fixtures/undo-rules.json';
import { createActivityRowsMock, dayIn, type Step } from './mock-activity';
import { pageDateOf, seedSampleItems } from './mock-activity-seed';
import { createJournalMock } from './mock-journal';
import { createConflictsMock } from './mock-sync-conflicts';
import { createTodoMock } from './mock-todo';

interface Page {
  query: ActivityQuery & { item?: unknown };
  limit: number;
  cursor?: 'previous';
  expect: { rows: string[]; days?: [string, number][]; more: boolean };
}

interface Case {
  rule: string;
  name: string;
  zone: string;
  steps: Step[];
  pages: Page[];
}

const briefOf = (page: ActivityTimeline) =>
  page.days.flatMap((d) => d.rows.map((r) => `${r.title}: ${r.kind}`));

function run(c: Case) {
  const mock = createActivityRowsMock();
  for (const step of c.steps) mock.apply(step);
  let next: string | null = null;
  for (const wanted of c.pages) {
    const query = { ...wanted.query } as ActivityQuery;
    const named = (wanted.query.item as { task?: number } | undefined)?.task;
    if (named !== undefined) query.item = mock.task(named);
    const got = mock.page({
      query,
      cursor: wanted.cursor === 'previous' ? next : null,
      limit: wanted.limit,
      zone: c.zone,
    });
    expect(briefOf(got), `${c.name}: rows`).toEqual(wanted.expect.rows);
    if (wanted.expect.days)
      expect(
        got.days.map((d) => [d.date, d.rows.length]),
        `${c.name}: days`,
      ).toEqual(wanted.expect.days);
    expect(got.next !== null, `${c.name}: more`).toBe(wanted.expect.more);
    next = got.next;
  }
}

describe('the shared Activity rules, against the browser mock', () => {
  for (const c of rules.cases as unknown as Case[]) {
    it(`${c.rule}: ${c.name}`, () => run(c));
  }
});

describe('Undo and the by-AI filter in the mock', () => {
  const zone = 'UTC';
  const tasks = () => {
    const mock = createActivityRowsMock();
    mock.apply({ at: '2026-10-20 09:00', op: 'task_create', title: 'Book dentist' });
    mock.apply({ at: '2026-10-20 10:00', op: 'task_done', task: 0 });
    return mock;
  };

  it('says which rows have an Undo and names each by its record', () => {
    const mock = tasks();
    expect(mock.rows.map((r) => [r.kind, r.undoable])).toEqual([
      ['created', true],
      ['done', true],
    ]);
    expect(new Set(mock.rows.map((r) => r.record.seq)).size).toBe(2);
  });

  it('adds an Undo row of its own, which can be undone in turn', () => {
    const mock = tasks();
    const done = mock.rows[1];
    const result = mock.handle('activity_undo', { record: done?.record }) as UndoResult;
    expect(result.clashes).toEqual([]);
    const undone = mock.rows.find((r) => r.source === 'undo');
    expect(undone?.undoes).toEqual(done?.record);
    expect(undone?.record).toEqual(result.new_record);
    expect(mock.rows).toHaveLength(3);
    // Redo.
    mock.handle('activity_undo', { record: result.new_record });
    expect(mock.rows).toHaveLength(4);
  });

  it('says what was undone and refuses to undo the same change twice', () => {
    const mock = tasks();
    const done = mock.rows[1]?.record;
    expect(mock.handle('activity_undone', { records: [done] })).toEqual([]);
    const result = mock.handle('activity_undo', { record: done }) as UndoResult;
    expect(mock.handle('activity_undone', { records: [done] })).toEqual([
      { record: done, by: result.new_record },
    ]);
    expect(() => mock.handle('activity_undo', { record: done })).toThrow(/already undone/);
    expect(mock.rows).toHaveLength(3);
    // Redo takes the Undo's place away: the change reads as not undone and can be undone again.
    mock.handle('activity_undo', { record: result.new_record });
    expect(mock.handle('activity_undone', { records: [done] })).toEqual([]);
    mock.handle('activity_undo', { record: done });
  });

  it('deletes what a creation made and says when it had later edits', () => {
    const mock = tasks();
    const result = mock.handle('activity_undo', { record: mock.rows[0]?.record }) as UndoResult;
    expect(result.had_later_edits).toBe(true);
    expect(mock.rows.at(-1)).toMatchObject({ kind: 'deleted', status: 'deleted' });
  });

  it('refuses a row that has no Undo and one that is not in the log', () => {
    const mock = createActivityRowsMock({ sample: true });
    const setting = mock.rows.find((r) => r.item.module === 'settings');
    expect(setting?.undoable).toBe(false);
    expect(() => mock.handle('activity_undo', { record: setting?.record })).toThrow();
    expect(() => mock.handle('activity_undo', { record: { device: 'x', seq: 99999 } })).toThrow();
  });

  it('keeps only the AI’s changes when asked', () => {
    const mock = tasks();
    expect(mock.page({ query: { by_ai: true }, limit: 50, zone }).days).toEqual([]);
    mock.addNow('Plan', 'created', undefined, 'ai');
    const rows = (query: ActivityQuery) =>
      mock.page({ query, limit: 50, zone }).days.flatMap((d) => d.rows);
    expect(rows({ by_ai: true }).map((r) => r.title)).toEqual(['Plan']);
    expect(rows({}).length).toBe(3);
  });
});

describe('the mock beyond the fixtures', () => {
  it('lists the hidden kinds and this device in its options', () => {
    const mock = createActivityRowsMock();
    const options = mock.handle('activity_options', {}) as ReturnType<
      typeof mock.handle
    > as import('./bindings').ActivityOptions;
    expect(options.kinds.find((k) => k.kind === 'reordered')?.hidden).toBe(true);
    expect(options.devices.filter((d) => d.this_device)).toHaveLength(1);
  });

  it("offers AI and Settings, and Sync's three kinds under every Module a Conflict can be about", () => {
    const mock = createActivityRowsMock();
    const options = mock.handle('activity_options', {}) as import('./bindings').ActivityOptions;
    expect(options.modules).toEqual(['journal', 'todo', 'ai', 'settings']);
    const has = (module: string, kind: string) =>
      options.kinds.find((k) => k.module === module && k.kind === kind);
    expect(has('settings', 'settings')?.hidden).toBe(true);
    expect(has('ai', 'asked')?.hidden).toBe(false);
    for (const module of options.modules)
      for (const kind of ['conflict', 'conflict_resolved', 'auto_resolved'])
        expect(has(module, kind), `${module}:${kind}`).toBeDefined();
    expect(options.kinds.some((k) => k.module === 'sync')).toBe(false);
  });

  it('tints only a Conflict still waiting, and says which one', () => {
    const mock = createActivityRowsMock({ sample: true });
    const found = mock.rows.filter((r) => r.kind === 'conflict');
    expect(found.length).toBeGreaterThan(0);
    for (const row of found) {
      expect(row.item.module).toBe('todo');
      expect(row.conflict).toBe('mock-conflict-notes');
    }
  });

  it('points a Conflict row at the Conflict of the same Task in the Sync mock', () => {
    const rows = createActivityRowsMock({ sample: true }).rows.filter((r) => r.conflict);
    const sync = createConflictsMock().handle('sync_conflicts', {}) as {
      needs_you: { id: string; subject: { kind: string; title?: string } }[];
    };
    expect(rows.length).toBeGreaterThan(0);
    for (const row of rows) {
      const found = sync.needs_you.find((c) => c.id === row.conflict);
      expect(found?.subject.title).toBe(row.title);
    }
  });

  it('has a deleted Conversation, a branched one and a resolved Conflict in the sample', () => {
    const kinds = new Set(createActivityRowsMock({ sample: true }).rows.map((r) => r.kind));
    for (const kind of ['conversation_deleted', 'branched', 'conflict_resolved'])
      expect(kinds.has(kind), kind).toBe(true);
  });

  it('reads a restored item as open again, with a Restored row', () => {
    const mock = createActivityRowsMock();
    mock.apply({ at: '2026-12-03 10:00', op: 'task_create', title: 'A' });
    mock.apply({ at: '2026-12-03 10:05', op: 'task_delete', task: 0 });
    const item = mock.task(0);
    expect(mock.rows.every((r) => r.status === 'deleted')).toBe(true);
    mock.restored(item);
    expect(mock.rows.every((r) => r.status === 'open')).toBe(true);
    expect(mock.rows.at(-1)?.kind).toBe('restored');
  });

  it('names a kind with its Module, or bare for every Module', () => {
    const mock = createActivityRowsMock();
    mock.apply({ at: '2026-12-03 10:00', op: 'task_create', title: 'A' });
    mock.apply({ at: '2026-12-03 10:05', op: 'task_delete', task: 0 });
    mock.apply({ at: '2026-12-03 10:10', op: 'entry_write', date: '2026-12-03', text: 'Hello' });
    const kinds = (names: string[]) =>
      mock
        .page({ query: { kinds: names }, limit: 50, zone: 'UTC' })
        .days.flatMap((d) => d.rows.map((r) => `${r.item.module}:${r.kind}`));
    expect(kinds(['todo:deleted'])).toEqual(['todo:deleted']);
    expect(kinds(['journal:deleted'])).toEqual([]);
    expect(kinds(['deleted'])).toEqual(['todo:deleted']);
    expect(kinds(['journal:written', 'todo:created']).sort()).toEqual([
      'journal:written',
      'todo:created',
    ]);
  });

  it('says what happened on the day the client names, in a sentence', () => {
    const mock = createActivityRowsMock();
    const today = dayIn(Date.now(), 'UTC') as string;
    const sentence = () =>
      (mock.handle('activity_summary', { zone: 'UTC', today }) as { sentence: string }).sentence;
    expect(sentence()).toBe('Today so far: nothing yet.');
    mock.addNow('A', 'done');
    mock.addNow('B', 'done');
    expect(sentence()).toBe('Today so far: 2 Tasks done.');
    const elsewhere = mock.handle('activity_summary', { zone: 'UTC', today: '2001-01-01' }) as {
      sentence: string;
    };
    expect(elsewhere.sentence).toBe('Today so far: nothing yet.');
  });

  it('leaves what was undone out of the sentence until it is done again', () => {
    const mock = createActivityRowsMock();
    const today = dayIn(Date.now(), 'UTC') as string;
    const sentence = () =>
      (mock.handle('activity_summary', { zone: 'UTC', today }) as { sentence: string }).sentence;
    mock.addNow('A', 'done');
    mock.addNow('B', 'done');
    const record = mock.rows.find((r) => r.kind === 'done')?.record;
    const undone = mock.handle('activity_undo', { record }) as { new_record: unknown };
    expect(sentence()).toBe('Today so far: 1 Task done.');
    // The page still lists both rows.
    const listed = mock.page({ query: {}, limit: 50, zone: 'UTC' }).days.flatMap((d) => d.rows);
    expect(listed.filter((r) => r.kind === 'done').length).toBe(2);
    mock.handle('activity_undo', { record: undone.new_record });
    expect(sentence()).toBe('Today so far: 2 Tasks done.');
  });

  it("counts the days that have rows under the page's own filters", () => {
    const mock = createActivityRowsMock();
    mock.apply({ at: '2026-12-01 10:00', op: 'task_create', title: 'A' });
    mock.apply({ at: '2026-12-01 10:05', op: 'task_done', task: 0 });
    mock.apply({ at: '2026-12-03 10:00', op: 'entry_write', date: '2026-12-03', text: 'Hello' });
    const days = (query: object) =>
      mock.handle('activity_days', { query, zone: 'UTC' }) as { date: string; count: number }[];
    expect(days({})).toEqual([
      { date: '2026-12-01', count: 2 },
      { date: '2026-12-03', count: 1 },
    ]);
    expect(days({ from: '2026-12-02', to: '2026-12-31' })).toEqual([
      { date: '2026-12-03', count: 1 },
    ]);
    expect(days({ modules: ['todo'] })).toEqual([{ date: '2026-12-01', count: 2 }]);
  });

  it('gives every row its kind label and the rest of its line as detail', () => {
    const mock = createActivityRowsMock();
    mock.apply({ at: '2026-12-03 10:00', op: 'task_create', title: 'A' });
    const row = mock.rows[0];
    expect(row?.label).toBe('Created');
    expect(row?.detail === '' || row?.line.startsWith('Created')).toBe(true);
  });

  it('seeds a sample week with rows on several days', () => {
    const mock = createActivityRowsMock({ sample: true });
    const page = mock.page({ query: {}, limit: 200, zone: 'UTC' });
    expect(page.days.length).toBeGreaterThan(3);
    expect(page.top).toBe(page.days[0]?.rows[0]?.key);
  });
});

describe('the sample week', () => {
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const at = (h: number) => new Date(2026, 11, 4, h, 7).getTime();
  const sample = (now: number) => {
    const mock = createActivityRowsMock({ sample: true, now: () => now });
    const todo = createTodoMock();
    const journal = createJournalMock();
    seedSampleItems(todo, journal, now);
    return { mock, todo, journal };
  };

  it('never has a row after now, so a row made now is the newest', () => {
    for (const h of [0, 3, 9, 10, 23]) {
      const now = at(h);
      const { mock } = sample(now);
      expect(
        mock.rows.filter((r) => r.at > now),
        `at ${h}:07`,
      ).toEqual([]);
      const top = mock.page({ query: {}, limit: 1, zone }).top as string;
      mock.addNow('New');
      expect((mock.page({ query: {}, limit: 1, zone }).top as string) > top, `at ${h}:07`).toBe(
        true,
      );
    }
  });

  it('names only Tasks and Entries the Todo and Journal mocks hold, so Open lands on them', () => {
    const { mock, todo, journal } = sample(at(11));
    const tasks = new Map(todo.exportDocs().map((d) => [d.id, d.values.title]));
    const entries = new Map(journal.exportDocs().map((d) => [d.id, d.values]));
    for (const r of mock.rows) {
      if (r.status === 'deleted') continue;
      if (r.item.entity === 'task') expect(tasks.get(r.item.id), r.item.id).toBe(r.title);
      if (r.item.entity === 'entry') {
        const entry = entries.get(r.item.id);
        expect(entry, r.item.id).toBeDefined();
        expect(String(entry?.body).startsWith(r.title.replace('…', '')), r.item.id).toBe(true);
        if (r.date) expect(entry?.page_date, r.item.id).toBe(r.date);
      }
    }
  });

  it('writes today as many Entries as the Journal has for today', () => {
    const now = at(11);
    const { mock, journal } = sample(now);
    const written = mock.rows.filter(
      (r) => r.kind === 'written' && dayIn(r.at, zone) === dayIn(now, zone),
    );
    const today = journal.exportDocs().filter((d) => d.values.page_date === pageDateOf(now, 0));
    expect(written).toHaveLength(today.length);
    expect(written.every((r) => r.date === pageDateOf(now, 0))).toBe(true);
  });
});

describe('Undo rows in the mock', () => {
  const zone = 'UTC';
  it('reads an Undo of a Done as Reopened, not a second Done', () => {
    const mock = createActivityRowsMock();
    const record = mock.addNow('Plan', 'done', 'task-1');
    mock.handle('activity_undo', { record });
    const rows = mock.page({ query: {}, limit: 50, zone }).days.flatMap((d) => d.rows);
    expect(rows[0]).toMatchObject({ kind: 'reopened', label: 'Reopened', source: 'undo' });
  });

  it('reports an armed clash on the next Undo and keeps it on the row', () => {
    const mock = createActivityRowsMock();
    const record = mock.addNow('Plan', 'done', 'task-2');
    mock.armClash('due_date', 'Fri 20 Dec', 'Mon 16 Dec');
    const result = mock.handle('activity_undo', { record }) as { clashes: { replaced: string }[] };
    expect(result.clashes[0]?.replaced).toBe('Fri 20 Dec');
    const rows = mock.page({ query: {}, limit: 50, zone }).days.flatMap((d) => d.rows);
    expect(rows[0]?.clashes[0]?.field).toBe('due_date');
  });

  it('makes "by AI" rows with their origin', () => {
    const mock = createActivityRowsMock();
    mock.addNow('Plan', 'created', 'task-3', 'ai', 'reflection/day/2026-12-16');
    expect(mock.rows[0]).toMatchObject({ source: 'ai', origin: 'reflection/day/2026-12-16' });
  });
});

interface UndoCase {
  rule: string;
  name: string;
  steps: Step[];
  expect: {
    rows?: { row: string; undoable: boolean; source?: string }[];
    summary?: { today: string; sentence: string };
    clashes?: { field: string; replaced: string; put_back: string }[];
  };
}

describe('the shared Undo rules, against the browser mock', () => {
  for (const c of undoRules.cases as unknown as UndoCase[]) {
    it(`${c.rule}: ${c.name}`, () => {
      const mock = createActivityRowsMock();
      for (const step of c.steps) mock.apply(step);
      const got = mock.page({ query: {}, limit: 200, zone: 'UTC' }).days.flatMap((d) => d.rows);
      if (c.expect.rows)
        expect(
          got.map((r) => ({
            row: `${r.title}: ${r.kind}`,
            undoable: r.undoable,
            ...(r.source ? { source: r.source } : {}),
          })),
        ).toEqual(c.expect.rows);
      if (c.expect.summary) {
        const said = mock.handle('activity_summary', {
          zone: 'UTC',
          today: c.expect.summary.today,
        }) as { sentence: string };
        expect(said.sentence).toBe(c.expect.summary.sentence);
      }
      if (c.expect.clashes) expect(got[0]?.clashes).toEqual(c.expect.clashes);
    });
  }
});
