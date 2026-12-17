import { describe, expect, it } from 'vitest';
import type { ActivityRowView, NextItem } from '../../lib/ipc/bindings';
import {
  appliedPhrase,
  askQuestion,
  dayWord,
  fixedActions,
  handledLine,
  handledLink,
  handledTargets,
  handledWord,
  nextSource,
  proposalLabel,
  replyEntryText,
  shortDay,
  splitFromNext,
  undoRecordOf,
} from './next-handled';

const TODAY = '2026-12-17'; // a Thursday
const ctx = { kind: 'day', start: '2026-12-16', soFarAt: null } as const;

describe('proposal labels', () => {
  it('says one new Task with its day', () => {
    expect(
      proposalLabel(
        { kind: 'new_tasks', tasks: [{ title: 'Book dentist', due_date: '2026-12-19' }] },
        TODAY,
      ),
    ).toBe('New Task: Book dentist \u00b7 Sat');
  });
  it('leaves the day out when there is none, and counts a split', () => {
    expect(proposalLabel({ kind: 'new_tasks', tasks: [{ title: 'Book dentist' }] }, TODAY)).toBe(
      'New Task: Book dentist',
    );
    expect(
      proposalLabel(
        { kind: 'new_tasks', tasks: [{ title: 'a' }, { title: 'b' }, { title: 'c' }] },
        TODAY,
      ),
    ).toBe('Split into 3 Tasks');
  });
  it('words changes, done and prompts', () => {
    const change = (c: object) => ({ kind: 'change_task', task_id: 't', change: c }) as never;
    expect(proposalLabel(change({ kind: 'reschedule', date: '2026-12-18' }), TODAY)).toBe(
      'Move to tomorrow',
    );
    expect(proposalLabel(change({ kind: 'wont_do' }), TODAY)).toBe('Mark Won\u2019t do');
    expect(proposalLabel(change({ kind: 'move', list: 'Home' }), TODAY)).toBe('Move to Home');
    expect(proposalLabel({ kind: 'done', task_id: 't' }, TODAY)).toBe('Mark done');
    expect(proposalLabel({ kind: 'journal_prompt', text: 'Why?' }, TODAY)).toBe(
      'Write about: Why?',
    );
  });
  it('names days by distance', () => {
    expect(dayWord(TODAY, TODAY)).toBe('today');
    expect(dayWord('2026-12-21', TODAY)).toBe('Mon');
    expect(dayWord('2026-12-28', TODAY)).toBe('Mon 28 Dec');
  });
});

describe('fixed actions and handled words', () => {
  const item = (extra: Partial<NextItem>): NextItem => ({
    key: 'k',
    kind: 'thread',
    line: 'l',
    ...extra,
  });
  it('offers each kind its own', () => {
    expect(fixedActions(item({ kind: 'intention' }))).toEqual(['make_task', 'already_done']);
    expect(fixedActions(item({ kind: 'due', source_module: 'todo', source_id: 't' }))).toEqual([
      'done',
      'reschedule',
      'wont_do',
    ]);
    expect(fixedActions(item({ kind: 'slipping' }))).toEqual([]);
    expect(fixedActions(item({ kind: 'win' }))).toEqual([]);
  });
  it('says what was done and where Open goes', () => {
    expect(handledWord('make_task')).toBe('Made a Task');
    expect(handledWord('reply')).toBe('Replied');
    expect(
      handledLink({ action: 'make_task', target: { kind: 'task', id: 'a b' }, on: TODAY }),
    ).toBe('mnemora://todo?task=a%20b');
    expect(
      handledLink({ action: 'ask', target: { kind: 'conversation', id: 'c' }, on: TODAY }),
    ).toBe('mnemora://ai?conversation=c');
    expect(handledLink({ action: 'reply', target: { kind: 'entry', id: 'e' }, on: TODAY })).toBe(
      'mnemora://journal?date=2026-12-17&entry=e',
    );
    expect(handledLink({ action: 'already_done', target: null, on: TODAY })).toBeNull();
  });
  it('marks fixed actions with the Reflection as origin', () => {
    expect(nextSource(ctx)).toBe('next:reflection/day/2026-12-16');
    expect(nextSource({ ...ctx, soFarAt: '14:30' })).toBe('next:sofar/day/2026-12-16@14:30');
  });
});

describe('Reply and Ask AI text', () => {
  it('quotes the item, linked to its Reflection, then the reply', () => {
    expect(replyEntryText('Book the dentist', ctx, ' Done on Friday. ')).toBe(
      '> [Book the dentist \u2014 Next, Wed 16 Dec](mnemora://ai?reflection=reflection%3Aday%3A2026-12-16)\n\nDone on Friday.',
    );
  });
  it('keeps brackets and line breaks of the item from breaking the link', () => {
    expect(replyEntryText('a [b]\nc', ctx, 'x')).toContain('> [a \\[b\\] c \u2014 Next');
  });
  it('builds the first question with the Source and a chip that splits off again', () => {
    const text = askQuestion(
      { line: 'Book the dentist', source_module: 'todo', source_id: 't1' },
      ctx,
    );
    expect(text).toContain(
      'Help me with: Book the dentist \u2014 from your Reflection of Wed 16 Dec',
    );
    expect(text).toContain('Source: Task t1');
    const split = splitFromNext(text);
    expect(split.text).not.toContain('From Next');
    expect(split.chip).toEqual({
      label: 'From Next \u00b7 Wed 16 Dec',
      link: 'mnemora://ai?reflection=reflection%3Aday%3A2026-12-16',
    });
  });
  it('leaves other questions alone', () => {
    expect(splitFromNext('How was my week?')).toEqual({ text: 'How was my week?', chip: null });
  });
});

describe('what Undo puts back', () => {
  const row = (source: ActivityRowView['source'], seq: number, undoable = true) =>
    ({ source, undoable, record: { device: 'd', seq } }) as ActivityRowView;
  it('picks the newest change made by the AI or a Next action', () => {
    expect(undoRecordOf([row(null, 3), row('next', 2), row('ai', 1)])).toEqual({
      device: 'd',
      seq: 2,
    });
  });
  it('picks nothing when only the person edited it since', () => {
    expect(undoRecordOf([row(null, 3), row('ai', 1, false)])).toBeNull();
  });
});

describe('the handled line', () => {
  it('names a day by its weekday within the week, else with its date', () => {
    expect(shortDay('2026-12-18', TODAY)).toBe('Fri');
    expect(shortDay(TODAY, TODAY)).toBe('Thu');
    expect(shortDay('2026-12-28', TODAY)).toBe('Mon 28 Dec');
  });

  it('puts the date or List on what a Proposal did', () => {
    expect(appliedPhrase('Rescheduled', '2026-12-18', TODAY)).toBe('Rescheduled to Fri');
    expect(appliedPhrase('Moved', 'Work', TODAY)).toBe('Moved to Work');
    expect(appliedPhrase('Made 3 Tasks', null, TODAY)).toBe('Made 3 Tasks');
  });

  it('says its own phrase and falls back to the action word', () => {
    const base = { action: 'proposal', detail: null } as const;
    expect(handledLine({ ...base, detail: 'Rescheduled to Fri' })).toBe('Rescheduled to Fri');
    expect(handledLine({ action: 'reply', detail: null })).toBe('Replied');
    expect(handledLine({ action: 'reply', detail: undefined })).toBe('Replied');
  });

  it('reads every target, or the one an older handling has', () => {
    const t = (id: string) => ({ kind: 'task', id });
    expect(handledTargets({ target: t('a'), targets: [t('a'), t('b'), t('c')] })).toHaveLength(3);
    expect(handledTargets({ target: t('a') })).toEqual([t('a')]);
    expect(handledTargets({ target: null, targets: [] })).toEqual([]);
    expect(
      handledLink({
        action: 'make_task',
        target: t('a'),
        targets: [t('a'), t('b')],
        detail: null,
        on: TODAY,
      }),
    ).toBe('mnemora://todo?task=a');
  });
});
