import { describe, expect, it } from 'vitest';
import type { AiReflectionsEvent, Reflection } from './bindings';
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
  it('lists a kind newest first and pages it', () => {
    const { mock } = setup();
    const first = mock.handle('ai_reflection_list', { kind: 'day', offset: 0, limit: 3 }) as {
      items: Reflection[];
      more: boolean;
    };
    expect(first.items.map((r) => r.start_date)).toEqual([
      '2026-12-15',
      '2026-12-14',
      '2026-12-13',
    ]);
    expect(first.more).toBe(true);
    const rest = mock.handle('ai_reflection_list', {
      kind: 'day',
      offset: 3,
      limit: 3,
    }) as typeof first;
    expect(rest.items).toHaveLength(2);
    expect(rest.more).toBe(false);
  });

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
    });
  });
});
