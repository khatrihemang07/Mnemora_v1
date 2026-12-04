import type { RoutePath } from '../../lib/router';
import { requestReveal } from './launcher.svelte';

/** What a Journal link names: a Page by its date, and optionally one Entry on it. */
export interface JournalLink {
  date: string | null;
  entry: string | null;
}

const DATE = /^\d{4}-\d{2}-\d{2}$/;

/** Reads `mnemora://journal?date=YYYY-MM-DD&entry=‹id›`. Anything unknown is left out, never an error. */
export function parseJournalLink(url: URL): JournalLink {
  const date = url.searchParams.get('date');
  return {
    date: date !== null && DATE.test(date) ? date : null,
    entry: url.searchParams.get('entry') || null,
  };
}

/**
 * The Journal's end of a link: the feed goes to the Page and flashes the Entry once the Journal
 * shows. A link without a (valid) date just opens the Journal.
 */
export function openJournalLink(url: URL): RoutePath {
  const { date, entry } = parseJournalLink(url);
  if (date) requestReveal(date, entry);
  return '/journal';
}
