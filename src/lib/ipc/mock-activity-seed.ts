/**
 * The Tasks and Entries behind the Activity mock's sample week (mock-activity.ts `seedSample`), put
 * into the Todo and Journal mocks under the same ids, so a row's Open lands on a real item and the
 * Home cards agree with the Activity card ("1 Entry written today" is an Entry the Journal has).
 * Dev only. mock-activity.test.ts checks that every item the sample names is here.
 */
import type { Doc } from './mock-sync-merge';
import { keyAfter } from './mock-todo-order';
import { subtaskDocs } from './mock-todo-seed-subtasks';

const DAY_MS = 86_400_000;

/** A Task of the sample: its id is the item id of its rows. */
export interface SampleTask {
  id: string;
  title: string;
  state: 'open' | 'done';
  /** Deleted (the History panel's Restore has something to restore). */
  deleted?: boolean;
  /** How long before now it was made, in days. */
  daysAgo: number;
}

export const SAMPLE_TASKS: SampleTask[] = [
  { id: 'i-pass', title: 'Renew passport', state: 'done', daysAgo: 120 },
  { id: 'i-rent', title: 'Pay rent', state: 'open', daysAgo: 3 },
  { id: 'i-water', title: 'Water plants', state: 'open', daysAgo: 30 },
  { id: 'i-pass2', title: 'Renew passport', state: 'done', daysAgo: 2 },
  { id: 'i-hdfc', title: 'Call HDFC about card', state: 'open', daysAgo: 1 },
  { id: 'i-hike', title: 'Plan weekend hike', state: 'open', daysAgo: 2 },
  { id: 'i-milk', title: 'Buy oat milk', state: 'open', daysAgo: 0 },
  { id: 'i-gym', title: 'Old gym plan', state: 'open', deleted: true, daysAgo: 20 },
];

/** An Entry of the sample, on the Page `daysAgo` days back. */
export interface SampleEntry {
  id: string;
  body: string;
  daysAgo: number;
}

export const SAMPLE_ENTRIES: SampleEntry[] = [
  { id: 'e-mon2', body: 'First cold morning, the radiator finally came on.', daysAgo: 3 },
  { id: 'e-mon', body: 'Entry on Mon 30 Nov', daysAgo: 4 },
  {
    id: 'e-wed1',
    body: 'Slept badly, lunch with Anika at the new place, going to bed early tonight.',
    daysAgo: 1,
  },
  {
    id: 'e-wed2',
    body: 'Quiet start: dinner with Ravi last night, then plans for the week.',
    daysAgo: 0,
  },
];

const pad = (n: number) => String(n).padStart(2, '0');

/** The local `YYYY-MM-DD` `daysAgo` days before `now`. */
export function pageDateOf(now: number, daysAgo: number): string {
  const d = new Date(now);
  d.setDate(d.getDate() - daysAgo);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** The Todo mock's and the Journal mock's `importDocs`, the only seam that takes ids of its own. */
export interface DocTarget {
  importDocs: (docs: Doc[]) => boolean;
}

/** Puts the sample's Tasks and Entries into the two mocks. */
export function seedSampleItems(todo: DocTarget, journal: DocTarget, now: number): void {
  let last: string | null = null;
  const tasks: Doc[] = SAMPLE_TASKS.map((t) => {
    last = keyAfter(last);
    const made = now - t.daysAgo * DAY_MS;
    return {
      entity: 'task',
      id: t.id,
      values: {
        list_id: null,
        title: t.title,
        notes: '',
        due_date: null,
        due_time: null,
        repeat_freq: null,
        repeat_every: null,
        repeat_days: null,
        repeat_mode: null,
        repeat_of: null,
        understood: null,
        priority: 4,
        state: t.state,
        closed_at: t.state === 'done' ? made : null,
        sort_key: last,
        created_at: made,
        deleted_at: t.deleted ? made : null,
      },
    };
  });
  todo.importDocs([...tasks, ...subtaskDocs(now, last)]);
  const offset = -new Date(now).getTimezoneOffset();
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  journal.importDocs(
    SAMPLE_ENTRIES.map((e) => {
      const written = now - e.daysAgo * DAY_MS;
      return {
        entity: 'entry',
        id: e.id,
        values: {
          body: e.body,
          page_date: pageDateOf(now, e.daysAgo),
          written_at: written,
          written_offset_min: offset,
          written_tz: zone,
          created_at: written,
          deleted_at: null,
        },
      };
    }),
  );
}
