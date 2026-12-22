import { describe, expect, it } from 'vitest';
import type { DoneDay, Task } from '../../lib/ipc/bindings';
import { COMPLETED_PAGE, doneSubline, inboxDone, pageCompleted } from './completed';

const task = (id: string, list_id: string | null = null): Task => ({ id, list_id }) as Task;
const days: DoneDay[] = [
  { date: '2026-12-22', tasks: [task('b'), task('work', 'l1'), task('a')] },
  { date: '2026-12-20', tasks: [task('sub'), task('old')] },
];
const ids = (tasks: readonly Task[]) => tasks.map((t) => t.id);
const at = (mode: Parameters<typeof inboxDone>[3], inTree = new Set<string>()) => {
  const done = inboxDone(days, '2026-12-22', inTree, mode);
  return { shown: ids(done.shown), folded: ids(done.folded) };
};

describe('inboxDone', () => {
  it('keeps Tasks with no List, newest first, today’s shown and earlier folded', () => {
    expect(at('today_shown')).toEqual({ shown: ['b', 'a'], folded: ['sub', 'old'] });
  });

  it('leaves out what the open tree already shows', () => {
    expect(at('today_shown', new Set(['a', 'sub']))).toEqual({ shown: ['b'], folded: ['old'] });
  });

  it('follows the Done-in-Lists Setting', () => {
    expect(at('shown')).toEqual({ shown: ['b', 'a', 'sub', 'old'], folded: [] });
    expect(at('folded')).toEqual({ shown: [], folded: ['b', 'a', 'sub', 'old'] });
    expect(at('hidden')).toEqual({ shown: [], folded: [] });
  });
});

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
