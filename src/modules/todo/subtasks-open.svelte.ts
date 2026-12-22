/**
 * Which parents list their Sub-tasks inline in Today and Upcoming (the "⤷n/m" chip, desktop). Kept
 * for the session, so switching between the two keeps them open; nothing is saved, and the stored
 * fold of the Inbox and Lists is another thing.
 */
import { SvelteSet } from 'svelte/reactivity';

const ids = new SvelteSet<string>();

export const openSubtasks = {
  has: (id: string): boolean => ids.has(id),
  toggle(id: string): void {
    if (!ids.delete(id)) ids.add(id);
  },
};
