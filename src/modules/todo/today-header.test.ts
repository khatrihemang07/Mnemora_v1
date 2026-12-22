import { describe, expect, it } from 'vitest';
import type { Task, TaskGroup } from '../../lib/ipc/bindings';
import { dayLine, openCount, progressPercent, todayHeading } from './today-header';

const group = (n: number): TaskGroup => ({
  key: { kind: 'plain' },
  adopt: [],
  tasks: Array.from({ length: n }, (_, i) => ({ id: `t${i}`, state: 'open' }) as Task),
});

describe('openCount', () => {
  it('adds up the open Tasks of every group, Overdue included', () => {
    expect(openCount([group(2), group(0), group(3)])).toBe(5);
    expect(openCount([])).toBe(0);
  });

  it('leaves out the done Sub-tasks a group keeps under their open parent', () => {
    const tree = group(2);
    tree.tasks.push({ id: 'sub', state: 'done' } as Task);
    expect(openCount([tree])).toBe(2);
  });
});

describe('progressPercent', () => {
  it('is the share done, rounded, and 0 with nothing due', () => {
    expect(progressPercent(1, 3)).toBe(33);
    expect(progressPercent(3, 3)).toBe(100);
    expect(progressPercent(0, 0)).toBe(0);
  });
});

describe('todayHeading', () => {
  it('reads "21 Dec · Today · Monday"', () => {
    expect(todayHeading('2026-12-21')).toBe('21 Dec · Today · Monday');
    expect(todayHeading('2027-01-05')).toBe('5 Jan · Today · Tuesday');
  });
});

describe('dayLine', () => {
  it('names a day as Today does, with its badge when it has one', () => {
    expect(dayLine('2026-12-21', '2026-12-21')).toBe('21 Dec · Today · Monday');
    expect(dayLine('2026-12-22', '2026-12-21')).toBe('22 Dec · Tomorrow · Tuesday');
    expect(dayLine('2026-12-25', '2026-12-21')).toBe('25 Dec · Friday');
    expect(dayLine('2026-12-20', '2026-12-21')).toBe('20 Dec · Yesterday · Sunday');
  });

  it('adds the year for another year', () => {
    expect(dayLine('2027-01-05', '2026-12-21')).toBe('5 Jan 2027 · Tuesday');
  });
});
