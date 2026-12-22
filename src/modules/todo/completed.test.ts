import { describe, expect, it } from 'vitest';
import type { DoneDay, Task } from '../../lib/ipc/bindings';
import { COMPLETED_PAGE, doneSection, doneSubline, pageCompleted } from './completed';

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

describe('doneSection', () => {
  const rows = (n: number) => Array.from({ length: n }, (_, i) => task(String(i)));
  const at = (over: Partial<Parameters<typeof doneSection>[0]>) =>
    doneSection({
      done: { mode: 'today_shown', shown: [], folded: [] },
      moreShown: false,
      moreFolded: false,
      shownLimit: 50,
      foldedLimit: 50,
      open: false,
      ...over,
    });

  it('offers Show more for unloaded rows done today with the fold shut, and claims no earlier ones', () => {
    const view = at({
      done: { mode: 'today_shown', shown: rows(50), folded: [] },
      moreShown: true,
    });
    expect(view.moreShownRows).toBe(true);
    expect(view.fold).toBeNull();
  });

  it('offers Show more for loaded rows that are not drawn yet', () => {
    const view = at({ done: { mode: 'today_shown', shown: rows(57), folded: [] } });
    expect(view.shown).toHaveLength(50);
    expect(view.moreShownRows).toBe(true);
    expect(view.fold).toBeNull();
  });

  it("keeps the fold's Show more for when it is open", () => {
    const done = { mode: 'today_shown' as const, shown: rows(1), folded: rows(50) };
    expect(at({ done, moreFolded: true })).toMatchObject({
      moreShownRows: false,
      moreFoldedRows: false,
      // The count is unknown while older ones are unloaded.
      fold: { label: 'Done earlier', count: null },
    });
    expect(at({ done, moreFolded: true, open: true }).moreFoldedRows).toBe(true);
  });

  it('counts the fold when it is all there', () => {
    const view = at({ done: { mode: 'folded', shown: [], folded: rows(7) }, open: true });
    expect(view.fold).toEqual({ label: 'Done', count: 7 });
    expect(view.folded).toHaveLength(7);
    expect(view.moreFoldedRows).toBe(false);
  });

  it('has Show more and no fold with All shown', () => {
    const view = at({ done: { mode: 'shown', shown: rows(50), folded: [] }, moreShown: true });
    expect(view).toMatchObject({ moreShownRows: true, fold: null });
  });

  it('is nothing when nothing was done', () => {
    expect(at({ done: { mode: 'hidden', shown: [], folded: [] } })).toMatchObject({
      shown: [],
      fold: null,
      moreShownRows: false,
    });
  });
});
