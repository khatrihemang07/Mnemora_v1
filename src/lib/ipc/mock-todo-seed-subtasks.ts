/**
 * Nested Sub-tasks for the browser mock, so `pnpm dev` without Tauri shows ADR 0029 straight
 * away: in the Inbox, "Plan the Goa trip" with three levels below it, one done Sub-task, one that
 * is due today and one due tomorrow (they show flat, with "↳ Plan the Goa trip", in Today and
 * Upcoming). Put in by `seedSampleItems` through the mock's `importDocs`.
 */
import { addDays } from '../ui/calendar';
import type { Doc } from './mock-sync-merge';
import { keyAfter } from './mock-todo-order';

interface Seed {
  id: string;
  title: string;
  parent: string | null;
  state?: 'open' | 'done';
  /** Days from today it is due; none for no date. */
  due?: number;
  collapsed?: boolean;
  priority?: number;
}

/** The tree, parents before their children; Sub-tasks sort in this order. */
export const SUBTASK_SEED: Seed[] = [
  { id: 's-goa', title: 'Plan the Goa trip', parent: null },
  { id: 's-flights', title: 'Book flights', parent: 's-goa', state: 'done' },
  { id: 's-hotel', title: 'Book hotel', parent: 's-goa', priority: 2 },
  { id: 's-compare', title: 'Compare prices', parent: 's-hotel' },
  { id: 's-terms', title: 'Check cancellation terms', parent: 's-compare' },
  { id: 's-deposit', title: 'Pay the deposit', parent: 's-hotel', due: 1 },
  { id: 's-agent', title: 'Call the travel agent', parent: 's-goa', due: 0 },
  { id: 's-pack', title: 'Pack', parent: 's-goa', collapsed: true },
  { id: 's-sunscreen', title: 'Sunscreen', parent: 's-pack' },
  { id: 's-charger', title: 'Phone charger', parent: 's-pack' },
  { id: 's-lonely', title: 'Renew the car insurance', parent: null },
];

const pad = (n: number) => String(n).padStart(2, '0');
const localDay = (now: number) => {
  const d = new Date(now);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
};

/** The seed as the docs `importDocs` takes, with sort keys after `last`. */
export function subtaskDocs(now: number, last: string | null): Doc[] {
  const today = localDay(now);
  let key = last;
  return SUBTASK_SEED.map((s, i) => {
    key = keyAfter(key);
    const made = now - (SUBTASK_SEED.length - i) * 60_000;
    const done = s.state === 'done';
    return {
      entity: 'task',
      id: s.id,
      values: {
        list_id: null,
        title: s.title,
        notes: '',
        due_date: s.due === undefined ? null : addDays(today, s.due),
        due_time: null,
        repeat_freq: null,
        repeat_every: null,
        repeat_days: null,
        repeat_mode: null,
        repeat_of: null,
        understood: null,
        priority: s.priority ?? 4,
        state: done ? 'done' : 'open',
        closed_at: done ? made : null,
        sort_key: key,
        parent_id: s.parent,
        collapsed: s.collapsed ?? false,
        created_at: made,
        deleted_at: null,
      },
    };
  });
}
