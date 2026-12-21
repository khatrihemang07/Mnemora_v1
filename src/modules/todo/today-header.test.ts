import { describe, expect, it } from 'vitest';
import type { Task, TaskGroup } from '../../lib/ipc/bindings';
import { openCount, progressPercent, todayHeading } from './today-header';

const group = (n: number): TaskGroup => ({
  key: { kind: 'plain' },
  adopt: [],
  tasks: Array.from({ length: n }, (_, i) => ({ id: `t${i}` }) as Task),
});

describe('openCount', () => {
  it('adds up the open Tasks of every group, Overdue included', () => {
    expect(openCount([group(2), group(0), group(3)])).toBe(5);
    expect(openCount([])).toBe(0);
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
