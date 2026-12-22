/**
 * The capture box's rules, as pure helpers: which words are dismissed (a tap on a highlight),
 * which highlight is under a tap, the `#List` suggestions and the keys that
 * drive them, which stretches of an old title Quick edit must not read again, how a multi-line
 * paste becomes one Task, and how the typed words and the property chips settle the fields.
 */
import type { Parsed, ParseSpan, RepeatRule, TextRange } from '../../lib/ipc/bindings';

/**
 * How the capture box is drawn. `box`: its own checkbox and frame (the quick edit row, the phone's
 * inline add, Quick add in a Sheet). `title`: only the title field, as the Task sheet edits it (no
 * checkbox or property chips; highlights, #List suggestions and the quick edit save stay). `docked`:
 * the phone's Quick add card above the keyboard (a round + menu and Add button). `floating`: the
 * Mac and web Quick add card (one row while empty, one-shot: the host closes it after an add).
 * `composer`: the desktop end-of-group bordered box (D25).
 */
export type CaptureVariant = 'box' | 'title' | 'docked' | 'floating' | 'composer';

/** Longest title; Rust enforces it too. The box never cuts a title to it: it shows the limit. */
export const MAX_TITLE = 500;

/** How long the title will be once saved (trimmed, in characters), and whether that is too long. */
export function titleLimit(text: string): { count: number; over: boolean } {
  const count = [...text.trim()].length;
  return { count, over: count > MAX_TITLE };
}

/**
 * How tall the title field may grow in the phone's Edit task view: the sheet's height less the
 * header, the Notes and the gaps, so the field fills the space down to the Notes above the keyboard.
 */
export function titleMaxHeight(a: {
  sheetH: number;
  header: number;
  notes: number;
  spacing: number;
}): number {
  return Math.max(56, Math.round(a.sheetH - a.header - a.notes - a.spacing));
}

/** A title is one line of text: every line break becomes one space. */
export function singleLine(text: string): string {
  return text.replace(/\r\n?|\n/g, ' ');
}

/**
 * Whether leaving the box (clicking away, Esc) must first ask: a new Task with text or notes, or an edit
 * whose title differs from the stored one, or whose properties were set by hand (`handTouched`).
 * Nothing to lose closes straight away.
 */
export function captureLeave(box: {
  mode: 'add' | 'edit';
  text: string;
  storedTitle: string | null;
  handTouched?: boolean;
  /** Notes typed in an add box. */
  notes?: string;
}): 'close' | 'ask' {
  const typed = box.text.trim();
  if (box.mode === 'add') return typed === '' && (box.notes ?? '').trim() === '' ? 'close' : 'ask';
  return typed === (box.storedTitle ?? '').trim() && !box.handTouched ? 'close' : 'ask';
}

// --- Dismissed words ----------------------------------------------------------------------------

/** What the user has decided about the words the parser found. */
export interface CaptureWords {
  /** Keys of words dismissed by a tap on their highlight. A key is `kind:word:tally`. */
  ignored: string[];
}

export const NO_WORDS: CaptureWords = { ignored: [] };

/** Dismisses a word (a tap on its highlight): it stays plain text. */
export function ignoreWord(words: CaptureWords, key: string): CaptureWords {
  if (words.ignored.includes(key)) return words;
  return { ignored: [...words.ignored, key] };
}

/** The words of these kinds, found anywhere in the reading, are dismissed. */
export function ignoreKinds(
  words: CaptureWords,
  parsed: Pick<Parsed, 'spans' | 'alternatives'> | null,
  kinds: string[],
): CaptureWords {
  const found = [...(parsed?.spans ?? []), ...(parsed?.alternatives ?? [])].filter((s) =>
    kinds.includes(s.kind),
  );
  return { ignored: [...new Set([...words.ignored, ...found.map((s) => s.key)])] };
}

/** Words that no longer appear in the text cannot be told apart from new ones: forget them. */
export function pruneWords(words: CaptureWords, known: ParseSpan[]): CaptureWords {
  const keys = new Set(known.map((s) => s.key));
  const ignored = words.ignored.filter((k) => keys.has(k));
  return ignored.length === words.ignored.length ? words : { ignored };
}

// --- #List suggestions -----------------------------------------------------------------------------

const TAG_CHAR = /[\p{L}\p{N}_-]/u;
const FOLD_EXTRA: Record<string, string> = { đ: 'd', ø: 'o', ł: 'l', ı: 'i' };

/** Lowercase with accents removed, as Rust folds a List name. */
export const foldTag = (s: string): string =>
  [...s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()]
    .map((c) => FOLD_EXTRA[c] ?? c)
    .join('');

/** The part of a List name a `#tag` can spell. */
export const tagOf = (name: string): string => [...name].filter((c) => TAG_CHAR.test(c)).join('');

const tagKey = (name: string): string => foldTag(tagOf(name));

/** The `#word` the caret ends: where its `#` is and what has been typed after it. */
export interface HashQuery {
  start: number;
  query: string;
}

/** The `#tag` being typed at the caret, or none. The caret must be at the end of the word. */
export function hashQuery(text: string, caret: number): HashQuery | null {
  const before = text.slice(0, caret);
  const m = /(^|\s)#([\p{L}\p{N}_-]*)$/u.exec(before);
  if (!m) return null;
  const next = text[caret];
  if (next !== undefined && !/\s/.test(next)) return null;
  const query = m[2] ?? '';
  return { start: caret - query.length - 1, query };
}

export interface SuggestList {
  id: string;
  name: string;
  emoji: string | null;
}

/** A row in the suggestions: a List, or the offer to make a new one. */
export type Suggestion =
  | { kind: 'list'; id: string; name: string; emoji: string | null }
  | { kind: 'new'; name: string };

/**
 * The Lists whose names start with what was typed (exact names first), or, when none does, the
 * offer of a new List. A bare `#`, and a tag of digits only (an issue number), suggest nothing new.
 */
export function listSuggestions(query: string, lists: SuggestList[]): Suggestion[] {
  const typed = foldTag(query);
  const matching = lists.filter((l) => tagKey(l.name).startsWith(typed));
  if (matching.length > 0) {
    const exact = matching.filter((l) => tagKey(l.name) === typed);
    return [...exact, ...matching.filter((l) => !exact.includes(l))].map((l) => ({
      kind: 'list' as const,
      id: l.id,
      name: l.name,
      emoji: l.emoji,
    }));
  }
  if (!query || /^\d+$/.test(query)) return [];
  return [{ kind: 'new', name: query }];
}

export type SuggestionKey =
  | { type: 'move'; index: number }
  | { type: 'accept' }
  | { type: 'dismiss' };

/**
 * What a key does while suggestions show: ↑ ↓ move (round the ends), Enter and Tab accept the
 * highlighted row (so Enter never adds the Task), Esc dismisses them. Other keys are the text's.
 */
export function suggestionKey(
  key: string,
  shift: boolean,
  state: { count: number; index: number },
): SuggestionKey | null {
  if (state.count === 0) return null;
  switch (key) {
    case 'ArrowDown':
      return { type: 'move', index: (state.index + 1) % state.count };
    case 'ArrowUp':
      return { type: 'move', index: (state.index - 1 + state.count) % state.count };
    case 'Enter':
    case 'Tab':
      return shift ? null : { type: 'accept' };
    case 'Escape':
      return { type: 'dismiss' };
    default:
      return null;
  }
}

/** The text with the `#tag` completed to the suggestion and a space after it, and the new caret. */
export function applySuggestion(
  text: string,
  hash: HashQuery,
  suggestion: Suggestion,
): { text: string; caret: number } {
  const tag = tagOf(suggestion.name) || hash.query;
  const before = text.slice(0, hash.start);
  const after = text.slice(hash.start + 1 + hash.query.length);
  const spaced = after.startsWith(' ') ? after : ` ${after}`;
  const done = `${before}#${tag}`;
  return { text: done + spaced, caret: done.length + 1 };
}

// --- Highlighting ----------------------------------------------------------------------------------

/** A stretch of the typed text, marked when the parser recognised it. */
export interface Segment {
  text: string;
  mark: boolean;
}

/** The text cut into plain and recognised stretches, for the highlight behind the field. */
export function markSegments(text: string, spans: Pick<ParseSpan, 'start' | 'end'>[]): Segment[] {
  const out: Segment[] = [];
  let at = 0;
  for (const s of [...spans].sort((a, b) => a.start - b.start)) {
    if (s.start < at || s.end > text.length) continue;
    if (s.start > at) out.push({ text: text.slice(at, s.start), mark: false });
    out.push({ text: text.slice(s.start, s.end), mark: true });
    at = s.end;
  }
  if (at < text.length) out.push({ text: text.slice(at), mark: false });
  return out;
}

/**
 * The highlight a tap landed in: the span holding the caret offset, its start included (a tap on
 * the left half of the first letter puts the caret there) and its end excluded, so a tap on the
 * blank after the last word never counts.
 */
export function spanAt<T extends Pick<ParseSpan, 'start' | 'end'>>(
  spans: T[],
  offset: number,
): T | null {
  return spans.find((s) => offset >= s.start && offset < s.end) ?? null;
}

/** A field's text and selection at one moment. */
export interface CaretSnapshot {
  text: string;
  start: number;
  end: number;
}

/**
 * Whether a caret put back after a tap on a highlight may still be applied: only while the text and
 * the selection are exactly what the tap left. Anything typed or moved since is the user's, and is
 * never pulled back.
 */
export function caretUntouchedSinceTap(tapped: CaretSnapshot, now: CaretSnapshot): boolean {
  return tapped.text === now.text && tapped.start === now.start && tapped.end === now.end;
}

/** The field's text and selection right now. */
export function caretOf(input: HTMLInputElement | HTMLTextAreaElement): CaretSnapshot {
  return { text: input.value, start: input.selectionStart ?? 0, end: input.selectionEnd ?? 0 };
}

// --- Quick edit: words already in the old title ----------------------------------------------------

const isSpace = (c: string | undefined): boolean => c !== undefined && /\s/.test(c);

/**
 * The stretches of the edited text that are the old title's words, untouched: the words before the
 * first change and after the last one, whole words only. Quick edit passes them to the parser so
 * that a week-old "tomorrow" is never read again; only the new text is.
 */
export function unchangedRanges(oldText: string, newText: string): TextRange[] {
  const max = Math.min(oldText.length, newText.length);
  let p = 0;
  while (p < max && oldText[p] === newText[p]) p++;
  // The prefix must end where a word does, in both texts; the suffix must start where one does.
  const wordEnd = (t: string, i: number) => i === t.length || isSpace(t[i]);
  while (p > 0 && !(wordEnd(oldText, p) && wordEnd(newText, p))) p--;
  let s = 0;
  while (s < max - p && oldText[oldText.length - 1 - s] === newText[newText.length - 1 - s]) s++;
  const wordStart = (t: string, i: number) => i === 0 || isSpace(t[i - 1]);
  while (
    s > 0 &&
    !(wordStart(oldText, oldText.length - s) && wordStart(newText, newText.length - s))
  ) {
    s--;
  }
  const out: TextRange[] = [];
  if (p > 0) out.push({ start: 0, end: p });
  if (s > 0) out.push({ start: newText.length - s, end: newText.length });
  return out;
}

// --- Pasting ---------------------------------------------------------------------------------------

/**
 * A multi-line paste is one Task: the first line is the title and the rest are its notes. Capture only:
 * Quick edit joins the lines into the title instead (`pasteIntoTitle`). A paste
 * with no line break is left to the field. A title over the limit stays whole (the box shows it).
 */
export function pasteParts(pasted: string): { title: string; notes: string } | null {
  const lines = pasted.replace(/\r\n?/g, '\n').replace(/\n+$/, '').split('\n');
  if (lines.length < 2) return null;
  const first = lines.findIndex((l) => l.trim() !== '');
  if (first < 0) return null;
  const head = (lines[first] as string).trim();
  const rest = lines.slice(first + 1).join('\n');
  return { title: head, notes: rest.trim() };
}

/**
 * A multi-line paste into Quick edit stays in the title: the lines are joined with single spaces
 * and replace the selection. (Capture is different on
 * purpose: there the first line is the title and the rest are notes, see `pasteParts`.) A paste
 * with no line break is left to the field; blank lines give null too.
 */
export function pasteIntoTitle(
  text: string,
  start: number,
  end: number,
  pasted: string,
): { text: string; caret: number } | null {
  const lines = pasted
    .replace(/\r\n?/g, '\n')
    .split('\n')
    .map((l) => l.trim())
    .filter(Boolean);
  if (lines.length < 2) return null;
  const insert = lines.join(' ');
  return {
    text: `${text.slice(0, start)}${insert}${text.slice(end)}`,
    caret: start + insert.length,
  };
}

// --- What the Task gets ----------------------------------------------------------------------------

/** What a Task has before the text says anything: its place, or its own fields in Quick edit. */
export interface CaptureBase {
  listId: string | null;
  date: string | null;
  time: string | null;
  repeat: RepeatRule | null;
  priority: number;
}

/** What the property chips set by hand; undefined means not touched, null means cleared. */
export interface CaptureHand {
  listId?: string | null;
  date?: string | null;
  time?: string | null;
  repeat?: RepeatRule | null;
  priority?: number;
}

export interface CaptureFields extends CaptureBase {
  /** A List from `#Name` that does not exist yet: made when the Task is added. */
  newList: string | null;
  /** The kinds of field the typed words set. */
  fromText: string[];
}

/**
 * The fields the Task will get: the words win over a chip, a chip over where the box opened. A
 * time with no date keeps the day the box opened on (an Upcoming day), and only a box that opened
 * with no day takes the parser's today-or-tomorrow.
 */
export function resolveFields(
  parsed: Parsed | null,
  hand: CaptureHand,
  base: CaptureBase,
): CaptureFields {
  const spans = parsed?.spans ?? [];
  const has = (kind: string) => spans.some((s) => s.kind === kind);
  const inherited = hand.date !== undefined ? hand.date : base.date;
  const date = has('date') ? (parsed?.date ?? null) : (inherited ?? parsed?.date ?? null);
  return {
    date,
    time: parsed?.time ?? (hand.time !== undefined ? hand.time : base.time),
    repeat: parsed?.repeat ?? (hand.repeat !== undefined ? hand.repeat : base.repeat),
    priority: parsed?.priority ?? hand.priority ?? base.priority,
    listId:
      parsed?.list_id ??
      (parsed?.new_list ? null : hand.listId !== undefined ? hand.listId : base.listId),
    newList: parsed?.new_list ?? null,
    fromText: [...new Set(spans.map((s) => s.kind))],
  };
}

/** Whether the When chip holds anything to clear: a date, a time or a Repeat alone. */
export const whenSet = (when: Pick<CaptureBase, 'date' | 'time' | 'repeat'>): boolean =>
  when.date !== null || when.time !== null || when.repeat !== null;

// --- The Priority chip on Mac and web --------------------------------------------------------------

/**
 * The name after a Priority is picked from the chip, and where the caret goes: the chip types "p1"
 * to "p3" into the text (over the word that already counts, `span`, else at the end), and Priority 4
 * takes that word out.
 */
export function typePriority(
  text: string,
  span: { start: number; end: number } | null,
  priority: number,
): { text: string; caret: number } {
  if (priority >= 4) {
    if (!span) return { text, caret: text.length };
    const before = text.slice(0, span.start).trimEnd();
    const after = text.slice(span.end).trimStart();
    return { text: [before, after].filter(Boolean).join(' '), caret: before.length };
  }
  const token = `p${priority}`;
  if (span) {
    return {
      text: `${text.slice(0, span.start)}${token}${text.slice(span.end)}`,
      caret: span.start + token.length,
    };
  }
  const base = text.trimEnd();
  const next = base ? `${base} ${token}` : token;
  return { text: next, caret: next.length };
}

/**
 * The name holds recognised words and nothing else, so there is no Task to send yet. Every add path
 * on Mac and web asks this (the capture box and the ⌘K palette); a phone still adds such a name.
 */
export function tokenOnly(text: string, spans: readonly { start: number; end: number }[]): boolean {
  if (spans.length === 0) return false;
  // Last first, so cutting one leaves the earlier offsets true.
  const rest = [...spans]
    .sort((a, b) => b.start - a.start)
    .reduce((left, s) => left.slice(0, s.start) + left.slice(s.end), text);
  return rest.trim() === '';
}
