import { describe, expect, it } from 'vitest';
import type { AiReflectionsEvent, Reflection } from './bindings';
import rules from './fixtures/next-rules.json';
import cases from './fixtures/reflection-next.json';
import { createReflectionsMock } from './mock-reflections';

const NOW = new Date('2026-12-16T10:00:00').getTime();
const local = { today: '2026-12-16', weekday: 'Wednesday', time_zone: 'UTC', week_start: 'mon' };

function setup() {
  const events: AiReflectionsEvent[] = [];
  const mock = createReflectionsMock({
    emit: (e) => events.push(e),
    weekStart: () => 'mon',
    providers: () => [],
    now: () => NOW,
    pauseMs: 0,
  });
  return { mock, events };
}

describe('the Reflections mock', () => {
  it('gives yesterday’s Next, and hides what was dismissed until it is taken back', () => {
    const { mock } = setup();
    const next = () =>
      mock.handle('ai_reflection_next', { today: '2026-12-16' }) as {
        current: boolean;
        date: string;
        items: { key: string }[];
      };
    const before = next();
    expect(before.current).toBe(true);
    expect(before.date).toBe('2026-12-15');
    const key = before.items[0]?.key as string;
    mock.handle('ai_next_dismiss', { key, today: '2026-12-16' });
    expect(next().items.map((i) => i.key)).not.toContain(key);
    mock.handle('ai_next_undismiss', { key, undo: true });
    expect(next().items.map((i) => i.key)).toContain(key);
  });

  it('is not current when yesterday has none', () => {
    const { mock } = setup();
    const view = mock.handle('ai_reflection_next', { today: '2026-12-18' }) as { current: boolean };
    expect(view.current).toBe(false);
  });

  it('the console shows a round 2 of 5, yesterday’s Day or an older one', () => {
    const { mock, events } = setup();
    mock.controls.making(true);
    expect(events.at(-1)?.status).toMatchObject({ state: 'making', done: 1, total: 5 });
    mock.controls.making(true, 4);
    expect(events.at(-1)?.status).toMatchObject({ state: 'making', start_date: '2026-12-12' });
    mock.controls.making(false);
    expect(events.at(-1)?.status.state).toBe('idle');
  });

  it('makes a finished period, announces it, and refuses one that is not over', async () => {
    const { mock, events } = setup();
    const made = (await mock.handle('ai_reflection_make', {
      kind: 'day',
      startDate: '2026-12-10',
      local,
    })) as Reflection;
    expect(made.id).toBe('reflection:day:2026-12-10');
    expect(events.at(-1)?.made).toEqual({ kind: 'day', start_date: '2026-12-10', updated: false });
    expect(events[0]?.status.state).toBe('making');
    expect(events[0]?.status).toMatchObject({ done: 0, total: 1 });
    await expect(
      Promise.resolve(
        mock.handle('ai_reflection_make', { kind: 'day', startDate: '2026-12-16', local }),
      ),
    ).rejects.toMatchObject({ code: 'validation' });
  });

  it('keeps the first time a Reflection was made when it is made again', async () => {
    const { mock } = setup();
    const first = (
      mock.handle('ai_reflection_get', { kind: 'day', startDate: '2026-12-15' }) as Reflection
    ).first_made_at;
    const again = (await mock.handle('ai_reflection_make', {
      kind: 'day',
      startDate: '2026-12-15',
      local,
    })) as Reflection;
    expect(again.first_made_at).toBe(first);
  });

  it('says a Day is finished at 01:00 the next morning, as Rust does', () => {
    const finished = (kind: string, startDate: string, now: string) => {
      const events: AiReflectionsEvent[] = [];
      const mock = createReflectionsMock({
        emit: (e) => events.push(e),
        weekStart: () => 'mon',
        providers: () => [],
        now: () => new Date(now).getTime(),
        pauseMs: 0,
      });
      return mock.handle('ai_reflection_finished', { kind, startDate, local });
    };
    expect(finished('day', '2026-12-15', '2026-12-16T00:30:00')).toBe(false);
    expect(finished('day', '2026-12-15', '2026-12-16T01:00:00')).toBe(true);
    expect(finished('week', '2026-12-07', '2026-12-16T10:00:00')).toBe(true);
    expect(finished('week', '2026-12-14', '2026-12-16T10:00:00')).toBe(false);
    expect(finished('month', '2026-11-01', '2026-12-16T10:00:00')).toBe(true);
  });

  describe('the rules it shares with Rust (fixtures/reflection-next.json)', () => {
    it.each(cases.keys)('keys an item: $name', ({ kind, line, source_id, key }) => {
      const { mock } = setup();
      mock.controls.keepOnly([{ start: '2026-12-15', next: [{ kind, line, source_id }] as never }]);
      const kept = mock.handle('ai_reflection_get', {
        kind: 'day',
        startDate: '2026-12-15',
      }) as Reflection;
      expect(kept.next[0]?.key).toBe(key);
    });

    it.each(cases.scenarios)('hides what was dismissed: $name', (scenario) => {
      const { mock } = setup();
      mock.controls.keepOnly(scenario.days as never);
      for (const { from, line, on } of scenario.dismiss) {
        const reflection = mock.handle('ai_reflection_get', {
          kind: 'day',
          startDate: from,
        }) as Reflection;
        const key = reflection.next.find((item) => item.line === line)?.key as string;
        mock.handle('ai_next_dismiss', { key, today: on });
      }
      for (const ask of scenario.next) {
        const next = mock.handle('ai_reflection_next', { today: ask.today }) as {
          items: { line: string }[];
        };
        expect(next.items.map((i) => i.line)).toEqual(ask.lines);
      }
      for (const shown of (scenario as { reflection?: { from: string; lines: string[] }[] })
        .reflection ?? []) {
        const reflection = mock.handle('ai_reflection_get', {
          kind: 'day',
          startDate: shown.from,
        }) as Reflection;
        expect(
          reflection.next.map((i) => i.line),
          `Reflection of ${shown.from}`,
        ).toEqual(shown.lines);
      }
    });
  });
});

describe('the Reflections page in the mock', () => {
  type Dates = import('./bindings').ReflectionDates;
  const dates = (mock: ReturnType<typeof setup>['mock'], from: string, to: string) =>
    mock.handle('ai_reflection_dates', { from, to, local }) as Dates;
  const backlog = (mock: ReturnType<typeof setup>['mock']) =>
    mock.handle('ai_reflection_backlog_list', {}) as import('./bindings').Backlog;
  const add = (mock: ReturnType<typeof setup>['mock'], starts: string[], kind = 'day') =>
    mock.handle('ai_reflection_backlog_add', {
      periods: starts.map((start_date) => ({ kind, start_date })),
      local,
    }) as import('./bindings').Backlog;

  it('says which days have records, which Weeks and Months can be made, and what is kept', () => {
    const { mock } = setup();
    const got = dates(mock, '2026-12-07', '2026-12-13');
    // The 8th is a multiple of 4 and not kept: quiet.
    expect(got.days).toEqual([
      '2026-12-07',
      '2026-12-09',
      '2026-12-10',
      '2026-12-11',
      '2026-12-12',
      '2026-12-13',
    ]);
    expect(got.weeks).toEqual(['2026-12-07']);
    expect(got.months).toEqual(['2026-12-01']);
    expect(got.kept).toEqual([
      { kind: 'week', start_date: '2026-12-07' },
      { kind: 'day', start_date: '2026-12-11' },
      { kind: 'day', start_date: '2026-12-12' },
      { kind: 'day', start_date: '2026-12-13' },
    ]);
    expect(got.earliest).toBe('2026-10-17');
  });

  it('makes a Month the picker offers even when it starts more than 60 days back', async () => {
    const { mock } = setup();
    expect(dates(mock, '2026-10-01', '2026-10-31').months).toEqual(['2026-10-01']);
    const made = (await mock.handle('ai_reflection_make', {
      kind: 'month',
      startDate: '2026-10-01',
      local,
    })) as Reflection;
    expect(made.start_date).toBe('2026-10-01');
  });

  it('flags a kept Reflection whose records changed, until it is made again', async () => {
    const { mock } = setup();
    expect(dates(mock, '2026-11-30', '2026-12-13').stale).toEqual([
      { kind: 'week', start_date: '2026-11-30' },
    ]);
    const stale = () =>
      mock.handle('ai_reflection_is_stale', { kind: 'week', startDate: '2026-11-30', local });
    expect(stale()).toBe(true);
    await mock.handle('ai_reflection_make', { kind: 'week', startDate: '2026-11-30', local });
    expect(stale()).toBe(false);
    expect(
      mock.handle('ai_reflection_is_stale', { kind: 'day', startDate: '2026-10-20', local }),
    ).toBe(false);
  });

  it('makes a Week by making its missing Days with records first, counting the steps', async () => {
    const { mock, events } = setup();
    await mock.handle('ai_reflection_make', { kind: 'week', startDate: '2026-11-23', local });
    const steps = events
      .filter((e) => e.status.state === 'making')
      .map((e) =>
        e.status.state === 'making'
          ? `${e.status.kind}:${e.status.start_date}:${e.status.step}/${e.status.of}`
          : '',
      );
    // The 24th and 28th are quiet.
    expect(steps).toEqual([
      'day:2026-11-23:1/6',
      'day:2026-11-25:2/6',
      'day:2026-11-26:3/6',
      'day:2026-11-27:4/6',
      'day:2026-11-29:5/6',
      'week:2026-11-23:6/6',
    ]);
    expect(mock.handle('ai_reflection_get', { kind: 'day', startDate: '2026-11-24' })).toBeNull();
    expect(
      mock.handle('ai_reflection_get', { kind: 'day', startDate: '2026-11-25' }),
    ).not.toBeNull();
  });

  it('reflects on a period under way without keeping it, with a Next that has Proposals', async () => {
    const { mock } = setup();
    const so = (await mock.handle('ai_reflection_so_far', {
      kind: 'week',
      startDate: '2026-12-14',
      local,
    })) as Reflection;
    expect(so.next.length).toBeGreaterThan(0);
    expect(so.next.every((i) => typeof i.key === 'string' && i.key !== '')).toBe(true);
    expect(so.next.some((i) => i.proposal != null)).toBe(true);
    expect(so.verdict).toMatch(/^So far/);
    expect(mock.handle('ai_reflection_get', { kind: 'week', startDate: '2026-12-14' })).toBeNull();
    await expect(
      Promise.resolve(
        mock.handle('ai_reflection_so_far', { kind: 'day', startDate: '2026-12-15', local }),
      ),
    ).rejects.toMatchObject({ code: 'validation' });
    await expect(
      Promise.resolve(
        mock.handle('ai_reflection_so_far', { kind: 'week', startDate: '2026-12-21', local }),
      ),
    ).rejects.toMatchObject({ code: 'validation' });
  });

  it('goes back to idle after a So far, the last event saying so', async () => {
    const { mock, events } = setup();
    await mock.handle('ai_reflection_so_far', { kind: 'week', startDate: '2026-12-14', local });
    expect(events.at(-1)?.status.state).toBe('idle');
  });

  it('makes the Backlog oldest first, removes quiet periods silently and counts the run', async () => {
    const { mock, events } = setup();
    add(mock, ['2026-10-22', '2026-10-20', '2026-10-21']);
    await mock.controls.settle();
    expect(backlog(mock).items).toEqual([]);
    expect(mock.handle('ai_reflection_get', { kind: 'day', startDate: '2026-10-20' })).toBeNull();
    expect(
      mock.handle('ai_reflection_get', { kind: 'day', startDate: '2026-10-21' }),
    ).not.toBeNull();
    const progress = events.map((e) => `${e.status.backlog.made}/${e.status.backlog.total}`);
    expect(progress).toContain('0/3');
    expect(progress).toContain('2/3');
    expect(events.at(-1)?.status.backlog).toMatchObject({ made: 0, total: 0, waiting: 0 });
    // Already-kept periods are not queued twice.
    expect(add(mock, ['2026-10-21']).items).toEqual([]);
  });

  it('stops with the reason when the Provider fails, keeps what was made, and goes on when resumed', async () => {
    const { mock, events } = setup();
    mock.controls.failBacklogAfter(1);
    add(mock, ['2026-10-21', '2026-10-22', '2026-10-23']);
    await mock.controls.settle();
    const stopped = backlog(mock);
    expect(stopped.stopped).toBe('The AI service rejected the key.');
    expect(stopped.items.map((i) => i.state)).toEqual(['failed', 'waiting']);
    expect(stopped.items[0]?.reason).toBe('The AI service rejected the key.');
    expect(events.at(-1)?.status.backlog).toMatchObject({ made: 1, total: 3 });
    mock.handle('ai_reflection_backlog_resume', {});
    await mock.controls.settle();
    expect(backlog(mock)).toMatchObject({ items: [], stopped: null });
  });

  it('pauses, removes and clears', async () => {
    const { mock } = setup();
    mock.handle('ai_reflection_backlog_pause', {});
    add(mock, ['2026-10-21', '2026-10-22', '2026-10-23']);
    await mock.controls.settle();
    expect(backlog(mock)).toMatchObject({ paused: true, waiting: 3 });
    const left = mock.handle('ai_reflection_backlog_remove', {
      kind: 'day',
      startDate: '2026-10-22',
    }) as import('./bindings').Backlog;
    expect(left.items.map((i) => i.start_date)).toEqual(['2026-10-21', '2026-10-23']);
    expect(mock.handle('ai_reflection_backlog_clear', {})).toMatchObject({
      items: [],
      paused: true,
    });
    mock.handle('ai_reflection_backlog_resume', {});
    add(mock, ['2026-10-21']);
    await mock.controls.settle();
    expect(
      mock.handle('ai_reflection_get', { kind: 'day', startDate: '2026-10-21' }),
    ).not.toBeNull();
  });

  describe('Proposals and handled Next items', () => {
    type Item = {
      key: string;
      kind: string;
      proposal?: { kind: string } | null;
      handled?: unknown;
    };
    const items = (mock: ReturnType<typeof setup>['mock']) =>
      (mock.handle('ai_reflection_next', { today: '2026-12-16' }) as { items: Item[] }).items;
    const local = { today: '2026-12-16', now: '10:00', offset_min: 0 };
    const reflection = {
      origin: { type: 'reflection', period: 'day', start: '2026-12-15' },
      proposal: null,
    };
    const act = (mock: ReturnType<typeof setup>['mock'], key: string, what: object) =>
      mock.handle('ai_next_act', { key, reflection, act: what, local }) as {
        summary: string;
        handled: { action: string; targets: { kind: string; id: string }[]; detail: string | null };
      };

    it('has a Proposal of each kind on the sample Next', () => {
      const { mock } = setup();
      const kinds = items(mock).map((i) => i.proposal?.kind);
      expect(new Set(kinds.filter(Boolean))).toEqual(
        new Set(['new_tasks', 'change_task', 'done', 'journal_prompt']),
      );
    });

    it('refuses a bad So far Proposal, a bad time and a Run as the origin', () => {
      const { mock } = setup();
      const so = (proposal: unknown, at: string | null = '14:20') =>
        mock.handle('ai_next_act', {
          key: 'x',
          reflection: {
            origin: { type: 'so_far', period: 'week', start: '2026-12-14', at },
            proposal,
          },
          act: { kind: 'proposal' },
          local,
        });
      expect(so({ kind: 'done', task_id: 't1' })).toMatchObject({ summary: 'Marked done' });
      expect(() => so({ kind: 'done', task_id: ' ' })).toThrow();
      expect(() =>
        so({ kind: 'change_task', task_id: 't', change: { kind: 'reschedule', date: 'soon' } }),
      ).toThrow();
      expect(() => so({ kind: 'done', task_id: 't1' }, '2pm')).toThrow(/real period/);
      expect(() => so({ kind: 'done', task_id: 't1' }, null)).toThrow(/real period/);
      expect(() =>
        mock.handle('ai_next_act', {
          key: 'x',
          reflection: { origin: { type: 'run', conversation: 'c', run: 'q' }, proposal: null },
          act: { kind: 'already_done' },
          local,
        }),
      ).toThrow();
    });

    it('keeps the records a write made with the handling, for Undo', () => {
      const written: string[] = [];
      const mock = createReflectionsMock({
        emit: () => {},
        weekStart: () => 'mon',
        providers: () => [],
        now: () => NOW,
        pauseMs: 0,
        written: ({ task, source, origin }) => {
          written.push(`${task} ${source} ${origin}`);
          return { device: 'd', seq: written.length };
        },
      });
      const key = (items(mock).find((i) => i.proposal?.kind === 'done') as Item).key;
      const done = act(mock, key, { kind: 'proposal' });
      expect(done.handled.targets).toEqual([
        { kind: 'task', id: 'i-rent', records: [{ device: 'd', seq: 1 }] },
      ]);
      expect(written).toEqual(['i-rent ai reflection/day/2026-12-15']);
    });

    it('marks an item handled: it stays with what was done, on any Reflection, until taken back', () => {
      const { mock } = setup();
      const key = (items(mock).find((i) => i.kind === 'intention') as Item).key;
      act(mock, key, { kind: 'make_task', task_id: 'made-1' });
      const shown = items(mock).find((i) => i.key === key);
      expect(shown?.handled).toEqual({
        action: 'make_task',
        targets: [{ kind: 'task', id: 'made-1', records: [] }],
        detail: null,
        on: '2026-12-16',
      });
      const kept = mock.handle('ai_reflection_get', {
        kind: 'day',
        startDate: '2026-12-15',
      }) as Reflection;
      expect(kept.next.find((i) => i.key === key)?.handled).toMatchObject({ action: 'make_task' });
      // An older Reflection takes it too: the key is the same.
      const older = mock.handle('ai_reflection_get', {
        kind: 'day',
        startDate: '2026-12-14',
      }) as Reflection;
      expect(older.next.find((i) => i.key === key)?.handled).toMatchObject({ action: 'make_task' });
      // The other items are untouched, and dismissing replaces handling.
      expect(items(mock).filter((i) => i.handled)).toHaveLength(1);
      mock.handle('ai_next_dismiss', { key, today: '2026-12-16' });
      expect(items(mock).map((i) => i.key)).not.toContain(key);
      act(mock, key, { kind: 'already_done' });
      expect(items(mock).find((i) => i.key === key)?.handled).toMatchObject({
        action: 'already_done',
      });
      mock.handle('ai_next_undo', { key });
      expect(items(mock).find((i) => i.key === key)?.handled).toBeNull();
      expect(() => mock.handle('ai_next_undo', { key })).toThrow();
      expect(() => act(mock, ' ', { kind: 'already_done' })).toThrow();
    });
  });

  describe('the shared Next rules, against the browser mock', () => {
    interface Step {
      item: number;
      act?: object;
      undo?: boolean;
      expect: {
        summary?: string;
        action?: string;
        detail?: string | null;
        targets?: number;
        error?: string;
        ok?: boolean;
        shows: string | null;
      };
    }
    interface Case {
      rule: string;
      name: string;
      tasks: unknown[];
      entries?: string[];
      next: { kind: string; line: string; task?: number; proposal?: unknown }[];
      steps: Step[];
    }
    const DAY = '2026-10-24';
    // The mock holds no Tasks: ids are only names here.
    const fill = (value: unknown): unknown => {
      if (typeof value === 'string')
        return /^\$[te]\d+$/.test(value)
          ? `${value.slice(1, 2) === 't' ? 'task' : 'entry'}-${value.slice(2)}`
          : value;
      if (Array.isArray(value)) return value.map(fill);
      if (value && typeof value === 'object')
        return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, fill(v)]));
      return value;
    };

    for (const c of rules.cases as unknown as Case[]) {
      it(`${c.rule}: ${c.name}`, () => {
        const { mock } = setup();
        mock.controls.keepOnly([
          {
            start: DAY,
            next: c.next.map(({ task, proposal, ...item }) => ({
              ...item,
              ...(task !== undefined ? { source_id: `task-${task}`, source_module: 'todo' } : {}),
              ...(proposal ? { proposal: fill(proposal) } : {}),
            })) as never,
          },
        ]);
        const kept = () =>
          (mock.handle('ai_reflection_get', { kind: 'day', startDate: DAY }) as Reflection).next;
        for (const step of c.steps) {
          const line = (c.next[step.item] as { line: string }).line;
          const key = (kept().find((i) => i.line === line) as { key: string }).key;
          const run = () =>
            step.undo
              ? mock.handle('ai_next_undo', { key })
              : (mock.handle('ai_next_act', {
                  key,
                  reflection: {
                    origin: { type: 'reflection', period: 'day', start: DAY },
                    proposal: null,
                  },
                  act: fill(step.act),
                  local: { today: rules.today, now: '12:00', offset_min: 0 },
                }) as {
                  summary: string;
                  handled: { action: string; detail: string | null; targets: unknown[] };
                });
          const { expect: want } = step;
          if (want.error) {
            expect(run, `${c.name}`).toThrow(new RegExp(want.error));
          } else if (want.ok) {
            run();
          } else {
            const acted = run() as ReturnType<typeof run> & {
              summary: string;
              handled: { action: string; detail: string | null; targets: unknown[] };
            };
            expect(acted.summary, `${c.name}: summary`).toBe(want.summary);
            expect(acted.handled.action, `${c.name}: action`).toBe(want.action);
            expect(acted.handled.detail, `${c.name}: detail`).toBe(want.detail);
            expect(acted.handled.targets, `${c.name}: targets`).toHaveLength(
              want.targets as number,
            );
          }
          expect(
            (kept().find((i) => i.line === line) as { handled?: { action: string } | null }).handled
              ?.action ?? null,
            `${c.name}: shows`,
          ).toBe(want.shows);
        }
      });
    }
  });
});
