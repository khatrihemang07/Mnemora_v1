/**
 * Runs the shared rule fixtures (fixtures/activity-rules.json) against the browser mock. The Rust
 * commands run the same file in src-tauri/src/activity_tests.rs, so the mock cannot drift from them
 * (ADR 0009). Keep `run` in step with `run_rule_case` there.
 */
import { describe, expect, it } from 'vitest';
import type { ActivityQuery, ActivityTimeline } from './bindings';
import rules from './fixtures/activity-rules.json';
import { createActivityRowsMock, type Step } from './mock-activity';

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

describe('the mock beyond the fixtures', () => {
  it('lists the hidden kinds and this device in its options', () => {
    const mock = createActivityRowsMock();
    const options = mock.handle('activity_options', {}) as ReturnType<
      typeof mock.handle
    > as import('./bindings').ActivityOptions;
    expect(options.kinds.find((k) => k.kind === 'reordered')?.hidden).toBe(true);
    expect(options.devices.filter((d) => d.this_device)).toHaveLength(1);
  });

  it('says what happened today in a sentence', () => {
    const mock = createActivityRowsMock();
    const empty = mock.handle('activity_summary', { zone: 'UTC' }) as { sentence: string };
    expect(empty.sentence).toBe('Nothing yet today.');
    mock.addNow('A', 'done');
    mock.addNow('B', 'done');
    const some = mock.handle('activity_summary', { zone: 'UTC' }) as { sentence: string };
    expect(some.sentence).toBe('Today: 2 Tasks done.');
  });

  it('seeds a sample week with rows on several days', () => {
    const mock = createActivityRowsMock({ sample: true });
    const page = mock.page({ query: {}, limit: 200, zone: 'UTC' });
    expect(page.days.length).toBeGreaterThan(3);
    expect(page.top).toBe(page.days[0]?.rows[0]?.key);
  });
});
