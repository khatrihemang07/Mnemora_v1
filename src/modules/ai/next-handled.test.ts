import { describe, expect, it } from 'vitest';
import type { NextItem } from '../../lib/ipc/bindings';
import {
  askQuestion,
  dayWord,
  dismissHidesHere,
  fixedActions,
  handledGlyph,
  handledLine,
  handledLink,
  handledTargets,
  handledWord,
  menuActions,
  nextRefOf,
  nextSource,
  proposalLabel,
  replyEntryText,
  rowActions,
  splitFromNext,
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
    const one = (kind: 'task' | 'entry' | 'conversation', id: string) => [{ kind, id }];
    expect(handledLink({ action: 'make_task', targets: one('task', 'a b'), on: TODAY })).toBe(
      'mnemora://todo?task=a%20b',
    );
    expect(handledLink({ action: 'ask', targets: one('conversation', 'c'), on: TODAY })).toBe(
      'mnemora://ai?conversation=c',
    );
    expect(handledLink({ action: 'reply', targets: one('entry', 'e'), on: TODAY })).toBe(
      'mnemora://journal?date=2026-12-17&entry=e',
    );
    expect(handledLink({ action: 'already_done', targets: [], on: TODAY })).toBeNull();
  });
  it('marks fixed actions with the Reflection as origin', () => {
    expect(nextSource(ctx)).toBe('next:reflection/day/2026-12-16');
    expect(nextSource({ ...ctx, soFarAt: '14:30' })).toBe('next:sofar/day/2026-12-16@14:30');
  });
  it('tells Rust where an item is, and sends the Proposal only for a So far', () => {
    const item = { proposal: { kind: 'done', task_id: 't' } } as const;
    expect(nextRefOf(item, ctx)).toEqual({
      origin: { type: 'reflection', period: 'day', start: '2026-12-16' },
      proposal: null,
    });
    expect(nextRefOf(item, { ...ctx, soFarAt: '14:30' })).toEqual({
      origin: { type: 'so_far', period: 'day', start: '2026-12-16', at: '14:30' },
      proposal: item.proposal,
    });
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
  it('builds the first question: it asks to talk it over, names the Source and has a chip that splits off again', () => {
    const text = askQuestion(
      { line: 'Book the dentist', source_module: 'todo', source_id: 't1' },
      ctx,
      { title: 'Book the dentist', date: '2026-12-15' },
    );
    expect(text).toContain('Tell me more about this and what I could do: Book the dentist');
    expect(text).toContain('It is from your Reflection of Wed 16 Dec.');
    expect(text).toContain('Source: Task t1 \u201cBook the dentist\u201d (Tue 15 Dec)');
    expect(text).not.toMatch(/\bhelp me\b/i);
    const split = splitFromNext(text);
    expect(split.text).not.toContain('From Next');
    expect(split.text).toContain('Source: Task \u201cBook the dentist\u201d (Tue 15 Dec)');
    expect(split.text).not.toContain('t1');
    expect(split.chip).toEqual({
      label: 'From Next \u00b7 Wed 16 Dec',
      link: 'mnemora://ai?reflection=reflection%3Aday%3A2026-12-16',
    });
  });
  it('leaves other questions alone', () => {
    expect(splitFromNext('How was my week?')).toEqual({ text: 'How was my week?', chip: null });
  });
});

describe('the handled line', () => {
  it('says its own phrase and falls back to the action word', () => {
    const base = { action: 'proposal', detail: null } as const;
    expect(handledLine({ ...base, detail: 'Rescheduled to Fri' })).toBe('Rescheduled to Fri');
    expect(handledLine({ action: 'reply', detail: null })).toBe('Replied');
    expect(handledLine({ action: 'reply', detail: undefined })).toBe('Replied');
  });

  it('reads every target', () => {
    const t = (id: string) => ({ kind: 'task' as const, id });
    expect(handledTargets({ targets: [t('a'), t('b'), t('c')] })).toHaveLength(3);
    expect(handledTargets({ targets: [] })).toEqual([]);
    expect(
      handledLink({
        action: 'make_task',
        targets: [t('a'), t('b')],
        detail: null,
        on: TODAY,
      }),
    ).toBe('mnemora://todo?task=a');
  });
});

describe('row and menu actions', () => {
  const item = (extra: Partial<NextItem>): NextItem => ({
    key: 'k',
    kind: 'thread',
    line: 'l',
    ...extra,
  });
  const task = { kind: 'due', source_module: 'todo', source_id: 't' } as const;
  const canDismiss = { canDismiss: true };
  const both = { canDismiss: true, hasOpen: true };

  it('lists a Task item as Reply, Ask AI, Done, Reschedule, Won\u2019t do, Dismiss', () => {
    expect(rowActions(item(task), canDismiss)).toEqual([
      'reply',
      'ask',
      'done',
      'reschedule',
      'wont_do',
      'dismiss',
    ]);
  });
  it('lists an intention as Reply, Ask AI, Make it a Task, Already done, Dismiss', () => {
    expect(rowActions(item({ kind: 'intention' }), canDismiss)).toEqual([
      'reply',
      'ask',
      'make_task',
      'already_done',
      'dismiss',
    ]);
  });
  it('lists any other item as Reply, Ask AI, Dismiss', () => {
    expect(rowActions(item({ kind: 'win' }), canDismiss)).toEqual(['reply', 'ask', 'dismiss']);
  });
  it('drops Dismiss where the row cannot be dismissed', () => {
    expect(rowActions(item({ kind: 'win' }), { canDismiss: false })).toEqual(['reply', 'ask']);
  });
  it('lets a Write about Proposal stand in for Reply', () => {
    const prompt = item({ kind: 'win', proposal: { kind: 'journal_prompt', text: 'Why?' } });
    expect(rowActions(prompt, canDismiss)).toEqual(['ask', 'dismiss']);
    // Other Proposals keep Reply.
    const done = item({ kind: 'win', proposal: { kind: 'done', task_id: 't' } });
    expect(rowActions(done, canDismiss)).toEqual(['reply', 'ask', 'dismiss']);
  });
  it('puts Open first in the menu, only when the item opens something', () => {
    expect(menuActions(item(task), both)).toEqual([
      'open',
      'done',
      'reschedule',
      'wont_do',
      'reply',
      'ask',
      'dismiss',
    ]);
    expect(menuActions(item({ kind: 'win' }), { canDismiss: false, hasOpen: false })).toEqual([
      'reply',
      'ask',
    ]);
  });
  it('offers Open with no kind actions: Open, Reply, Ask AI, Dismiss', () => {
    expect(menuActions(item({ kind: 'win' }), both)).toEqual(['open', 'reply', 'ask', 'dismiss']);
  });
  it('keeps Reply in the menu even for a Write about Proposal', () => {
    const prompt = item({ kind: 'win', proposal: { kind: 'journal_prompt', text: 'Why?' } });
    expect(menuActions(prompt, { canDismiss: true, hasOpen: false })).toEqual([
      'reply',
      'ask',
      'dismiss',
    ]);
  });
});

describe('handled glyph', () => {
  it('matches the action button\u2019s icon', () => {
    expect(handledGlyph('done')).toBe('check');
    expect(handledGlyph('reply')).toBe('check');
    expect(handledGlyph('make_task')).toBe('check');
    expect(handledGlyph('already_done')).toBe('check');
    expect(handledGlyph('proposal')).toBe('check');
    expect(handledGlyph('ask')).toBe('check');
    expect(handledGlyph('wont_do')).toBe('circle_slash');
    expect(handledGlyph('reschedule')).toBe('calendar_clock');
  });
});

describe('dismissHidesHere', () => {
  it('hides a Slipping or Due item only in a Reflection that ended before today', () => {
    expect(dismissHidesHere({ kind: 'slipping' }, '2026-12-15', '2026-12-17')).toBe(true);
    expect(dismissHidesHere({ kind: 'due' }, '2026-12-17', '2026-12-17')).toBe(false);
  });
  it('hides every other kind wherever it is', () => {
    expect(dismissHidesHere({ kind: 'win' }, '2026-12-17', '2026-12-17')).toBe(true);
    expect(dismissHidesHere({ kind: 'intention' }, '2026-12-20', '2026-12-17')).toBe(true);
  });
});
