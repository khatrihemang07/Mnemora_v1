import type { JsonValue } from '../../lib/ipc/bindings';

/** Typed view of the `journal.*` Preferences. Rust validates; this only narrows and fills fallbacks. */
export interface JournalSettings {
  /** The "N entries · N words" line in Page headers. */
  pageSummary: boolean;
}

export function readJournal(values: Record<string, JsonValue> = {}): JournalSettings {
  return { pageSummary: values['journal.page_summary'] !== false };
}
