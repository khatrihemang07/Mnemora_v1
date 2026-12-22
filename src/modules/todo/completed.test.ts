import { describe, expect, it } from 'vitest';
import type { DoneDay, Task } from '../../lib/ipc/bindings';
import { COMPLETED_PAGE, doneSubline, pageCompleted } from './completed';

const task = (id: string, list_id: string | null = null): Task => ({ id, list_id }) as Task;
const days: DoneDay[] = [
  { date: '2026-12-22', tasks: [task('b'), task('work', 'l1'), task('a')] },
  { date: '2026-12-20', tasks: [task('sub'), task('old')] },
];
describe('pageCompleted', () => {
  const many = Array.from({ length: COMPLETED_PAGE + 3 }, (_, i) => task(String(i)));

  it('draws one page of rows and says more wait', () => {
    const page = pageCompleted(many, COMPLETED_PAGE);
    expect(page.rows).toHaveLength(50);
    expect(page.more).toBe(true);
  });

  it('draws everything that fits', () => {
    expect(pageCompleted(many, 100)).toEqual({ rows: many, more: false });
  });
});

describe('doneSubline', () => {
  it('counts the done Tasks, saying so while older days are still unloaded', () => {
    expect(doneSubline(days, false)).toBe('5 tasks');
    expect(doneSubline(days, true)).toBe('5+ tasks');
    expect(doneSubline([{ date: '2026-12-22', tasks: [task('a')] }], false)).toBe('1 task');
  });
});
