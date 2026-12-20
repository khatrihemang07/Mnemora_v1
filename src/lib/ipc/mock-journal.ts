/**
 * In-memory Journal for the browser-only IPC mock. Mirrors the rules in crates/journal
 * (blank text rejected, valid dates, word count, ordering, moves, month days, search). Every result is a JSON copy, like real
 * IPC: handing out live objects would let the UI mutate the "database".
 */

import { toggleTaskLine } from '../ui/markdown/tasks';
import type { AppError, Entry, NewEntry, Page, PageDirection } from './bindings';
import { pageDates, validDate } from './mock-journal-pages';
import { plainText, searchEntries } from './mock-journal-search';
import { seedJournalEntries } from './mock-journal-seed';
import { type Doc, textMerge, textOf } from './mock-sync-merge';

const MAX_OFFSET_MIN = 14 * 60;
const MAX_ZONE_CHARS = 64;
const MAX_PAGES = 100;
const EDIT_GRACE_MS = 10 * 60_000;
const STYLE_MARKS = /[*_~=`]/g;
const TODAY_SNIPPET_CHARS = 140;

const fail = (code: AppError['code'], message: string): AppError => ({
  code,
  message,
  details: null,
});
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v));

function stripLinePrefix(line: string): string {
  return line
    .trimStart()
    .replace(/^(>\s*)+/, '')
    .replace(/^#+\s*/, '')
    .replace(/^([-*+]|\d+[.)])\s+/, '')
    .replace(/^\[[ xX]\]\s+/, '');
}

function wordCount(text: string): number {
  return text
    .split('\n')
    .flatMap((line) =>
      stripLinePrefix(line)
        .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
        .replace(STYLE_MARKS, ' ')
        .split(/\s+/),
    )
    .filter((w) => /[\p{L}\p{N}]/u.test(w)).length;
}

/** Mirrors `shorten` in crates/journal/src/today.rs: cut on a word, with an ellipsis. */
function shorten(text: string): string {
  const chars = [...text];
  if (chars.length <= TODAY_SNIPPET_CHARS) return text;
  let end = TODAY_SNIPPET_CHARS;
  while (end > 0 && chars[end] !== ' ') end--;
  if (end === 0) end = TODAY_SNIPPET_CHARS;
  return `${chars.slice(0, end).join('').trimEnd()}…`;
}

function mockId(): string {
  return crypto.randomUUID();
}

/**
 * Switches to simulate failures. `?fail=journal_update` turns `failUpdate` on from the start, and
 * `?fail=journal_pages` turns on `failPages`.
 */
export interface JournalMockFlags {
  failUpdate: boolean;
  failPages?: boolean;
}

/**
 * `seed` fills a sample Journal (dev only: `?seed=journal`); otherwise it starts empty. `flags` is
 * live: flip `failUpdate` to make saves fail, and back to let a Retry succeed.
 */
export function createJournalMock(seed = false, flags: JournalMockFlags = { failUpdate: false }) {
  const all: Entry[] = seed ? seedJournalEntries(new Date(), mockId) : [];
  /** id -> when it was deleted. Deleted Entries stay in `all` so a restore keeps their place. */
  const deleted = new Map<string, number>();
  const live = () => all.filter((e) => !deleted.has(e.id));
  const find = (id: unknown) => live().find((e) => e.id === id);
  const missing = () => fail('not_found', 'That Entry no longer exists');
  /** Entries an editor holds (Rust: `editing_hold` with scope `*`), and the text waiting for them. */
  const held = new Set<string>();
  const waiting = new Map<string, string>();
  /** The text an Entry had when a change for it first had to wait: what the person went on typing from. */
  const bases = new Map<string, string>();
  const wait = (entry: Entry, text: string) => {
    if (!waiting.has(entry.id)) bases.set(entry.id, entry.body);
    waiting.set(entry.id, text);
  };

  const edit = (entry: Entry, text: string) => {
    const now = Date.now();
    entry.body = text;
    entry.word_count = wordCount(text);
    entry.updated_at = now;
    if (now - entry.written_at > EDIT_GRACE_MS) entry.edited_at = now;
  };

  return {
    /** Set by the IPC mock: tells the UI that Journal data changed behind its back. */
    onRemoteChange: undefined as (() => void) | undefined,
    /**
     * Set by the IPC mock: a held change and the person's own typing clashed when the editor let
     * go. The typing shows (it is the newer); the Conflict keeps the other text, as in Rust.
     */
    onHeldClash: undefined as
      | ((c: { entry: Entry; base: string; showing: string; other: string }) => void)
      | undefined,

    /** A live Entry's text (the Attachments mock asks, to keep a text-less Entry's last file). */
    bodyOf: (id: string) => find(id)?.body,

    handles: (cmd: string) => cmd.startsWith('journal_') || cmd.startsWith('editing_'),

    /**
     * Another device editing an Entry (the Entry `id`, else the newest one on screen). An Entry
     * an editor holds keeps its text until the editor lets go, as in Rust. True when the Entry's
     * text changed now, so the caller refreshes the Journal's views.
     */
    simulateRemoteEdit(text: string, id?: string): boolean {
      const entry = id ? find(id) : live().sort((x, y) => y.written_at - x.written_at)[0];
      if (!entry) return false;
      if (held.has(entry.id)) {
        wait(entry, text);
        return false;
      }
      edit(entry, text);
      return true;
    },

    /**
     * Another device writing a new Entry on `pageDate` (`YYYY-MM-DD`; default: today here). Returns
     * its id, or null for blank text; the caller refreshes the Journal's views.
     */
    simulateRemoteEntry(text: string, pageDate?: string): string | null {
      if (!text.trim()) return null;
      const now = new Date();
      const entry: Entry = {
        id: mockId(),
        page_date:
          pageDate ??
          `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`,
        body: '',
        written_at: now.getTime(),
        written_offset_min: -now.getTimezoneOffset(),
        written_tz: 'UTC',
        edited_at: null,
        word_count: 0,
        created_at: now.getTime(),
        updated_at: now.getTime(),
      };
      all.push(entry);
      edit(entry, text);
      entry.edited_at = null;
      return entry.id;
    },

    /** Sync's view of the Entries (mock-sync-merge.ts), deleted ones too. A browser-only seam. */
    exportDocs(): Doc[] {
      return all.map((e) => ({
        entity: 'entry' as const,
        id: e.id,
        values: {
          body: e.body,
          page_date: e.page_date,
          written_at: e.written_at,
          written_offset_min: e.written_offset_min,
          written_tz: e.written_tz,
          created_at: e.created_at,
          deleted_at: deleted.get(e.id) ?? null,
        },
      }));
    },

    /** Takes in what a sync merged; an Entry an editor holds waits for it to let go. True when anything changed now. */
    importDocs(docs: Doc[]): boolean {
      let changed = false;
      for (const d of docs.filter((x) => x.entity === 'entry')) {
        const v = d.values;
        let entry = all.find((e) => e.id === d.id);
        if (!entry) {
          const now = Date.now();
          entry = {
            id: d.id,
            page_date: String(v.page_date),
            body: '',
            written_at: Number(v.written_at),
            written_offset_min: Number(v.written_offset_min),
            written_tz: String(v.written_tz),
            edited_at: null,
            word_count: 0,
            created_at: Number(v.created_at),
            updated_at: now,
          };
          all.push(entry);
          edit(entry, String(v.body));
          entry.edited_at = null;
          changed = true;
        } else if (entry.body !== v.body) {
          if (held.has(entry.id)) wait(entry, String(v.body));
          else {
            edit(entry, String(v.body));
            changed = true;
          }
        }
        const gone = v.deleted_at ?? null;
        if (gone === null && deleted.delete(d.id)) changed = true;
        if (gone !== null && !deleted.has(d.id)) {
          deleted.set(d.id, Number(gone));
          changed = true;
        }
      }
      return changed;
    },

    handle(cmd: string, a: Record<string, unknown>): unknown {
      switch (cmd) {
        case 'editing_hold':
          if (a.entity === 'journal_entry') held.add(a.entityId as string);
          return null;
        case 'editing_release': {
          const id = a.entityId as string;
          held.delete(id);
          const text = waiting.get(id);
          const base = bases.get(id);
          waiting.delete(id);
          bases.delete(id);
          const entry = find(id);
          if (text !== undefined && entry) {
            // Rust (held.rs, texts.rs): the text is the three-way merge of what waited and what the
            // person typed since. They typed after it arrived, so on a clash their words show.
            const typed = entry.body;
            const merged =
              base === undefined || typed === base ? text : textOf(textMerge(base, text, typed));
            if (merged !== entry.body) {
              edit(entry, merged);
              this.onRemoteChange?.();
            }
            if (base !== undefined && typed !== base && merged !== text && typed !== text)
              if (textMerge(base, text, typed).some((p) => 'clash' in p))
                this.onHeldClash?.({ entry, base, showing: merged, other: text });
          }
          return null;
        }
        case 'journal_entry_create': {
          const n = a.entry as NewEntry;
          if (!n.text.trim() && a.allowBlank !== true)
            throw fail('validation', "An Entry can't be blank");
          if (!validDate(n.page_date)) throw fail('validation', 'Not a valid date');
          if (!n.written_tz.trim() || [...n.written_tz].length > MAX_ZONE_CHARS) {
            throw fail('validation', 'Not a valid time zone');
          }
          if (Math.abs(n.written_offset_min) > MAX_OFFSET_MIN) {
            throw fail('validation', 'Not a valid time zone offset');
          }
          const now = Date.now();
          const entry: Entry = {
            id: mockId(),
            page_date: n.page_date,
            body: n.text,
            written_at: now,
            written_offset_min: n.written_offset_min,
            written_tz: n.written_tz,
            edited_at: null,
            word_count: wordCount(n.text),
            created_at: now,
            updated_at: now,
          };
          all.push(entry);
          return copy(entry);
        }
        case 'journal_entry_update': {
          if (flags.failUpdate) {
            throw {
              ...fail('database', 'Could not save the entry'),
              details: 'mock: simulated save failure',
            };
          }
          const text = a.text as string;
          if (!text.trim() && a.allowBlank !== true)
            throw fail('validation', "An Entry can't be blank");
          const entry = find(a.id);
          if (!entry) throw missing();
          const now = Date.now();
          entry.body = text;
          entry.word_count = wordCount(text);
          entry.updated_at = now;
          // The last edit: moves on every update past 10 minutes after it was written.
          if (now - entry.written_at > EDIT_GRACE_MS) entry.edited_at = now;
          return copy(entry);
        }
        case 'journal_entry_toggle_task': {
          const entry = find(a.id);
          if (!entry) throw missing();
          const body = toggleTaskLine(entry.body, a.line as number);
          if (body === null) throw fail('validation', 'That line is not a checklist item');
          entry.body = body;
          entry.updated_at = Date.now();
          return copy(entry);
        }
        case 'journal_entry_move': {
          const pageDate = a.pageDate as string;
          if (!validDate(pageDate)) throw fail('validation', 'Not a valid date');
          const entry = find(a.id);
          if (!entry) throw missing();
          if (entry.page_date !== pageDate) {
            entry.page_date = pageDate;
            entry.updated_at = Date.now();
          }
          return copy(entry);
        }
        case 'journal_month_days': {
          const year = a.year as number;
          const month = a.month as number;
          if (!(year >= 1 && year <= 9999) || !(month >= 1 && month <= 12)) {
            throw fail('validation', 'Not a valid month');
          }
          const prefix = `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}-`;
          return [
            ...new Set(
              live()
                .filter((e) => e.page_date.startsWith(prefix))
                .map((e) => e.page_date),
            ),
          ].sort();
        }
        case 'journal_entry_delete': {
          const entry = find(a.id);
          if (!entry) throw missing();
          const now = Date.now();
          entry.updated_at = now;
          deleted.set(entry.id, now);
          return null;
        }
        case 'journal_entry_restore': {
          const entry = all.find((e) => e.id === a.id && deleted.has(e.id));
          if (!entry) throw missing();
          deleted.delete(entry.id);
          entry.updated_at = Date.now();
          return copy(entry);
        }
        case 'journal_today': {
          const date = a.today as string;
          if (!validDate(date)) throw fail('validation', 'Not a valid date');
          const day = live().filter((e) => e.page_date === date);
          const last = day.reduce<Entry | null>(
            (best, e) => (best === null || e.written_at >= best.written_at ? e : best),
            null,
          );
          return copy({
            count: day.length,
            latest: last && {
              id: last.id,
              written_at: last.written_at,
              written_offset_min: last.written_offset_min,
              written_tz: last.written_tz,
              snippet: shorten(plainText(last.body)),
            },
          });
        }
        case 'journal_search':
          return copy(
            searchEntries(
              live(),
              a.query as string,
              a.from as string | null,
              a.to as string | null,
            ),
          );
        case 'journal_pages': {
          if (flags.failPages) {
            throw {
              ...fail('database', 'Could not read the Journal'),
              details: 'mock: simulated load failure',
            };
          }
          const cursor = a.cursor as string | null;
          if (cursor !== null && !validDate(cursor)) throw fail('validation', 'Not a valid date');
          const limit = Math.min(MAX_PAGES, Math.max(1, a.limit as number));
          const entries = live();
          const dates = pageDates(
            entries.map((e) => e.page_date),
            cursor,
            a.direction as PageDirection,
            limit,
          );
          if (dates === null) throw fail('validation', 'Newer Pages need a date to start from');
          const pages: Page[] = dates.map((date) => {
            const list = entries
              .filter((e) => e.page_date === date)
              .sort((x, y) => x.written_at - y.written_at);
            return {
              date,
              entry_count: list.length,
              word_count: list.reduce((n, e) => n + e.word_count, 0),
              entries: list,
            };
          });
          return copy(pages);
        }
        default:
          return undefined;
      }
    },
  };
}
