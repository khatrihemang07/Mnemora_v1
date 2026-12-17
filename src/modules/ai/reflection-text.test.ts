import { describe, expect, it } from 'vitest';
import type {
  NextItem,
  Reflection,
  ReflectionNext,
  ReflectionStatus,
} from '../../lib/ipc/bindings';
import {
  askAboutText,
  backlogLine,
  cascadeProgress,
  entryDateOf,
  homeNote,
  olderDayName,
  quietLine,
  reflectionMarkdown,
  reflectionsBar,
  settingsStatus,
  smallPrint,
  soFarLabel,
  updatedLabel,
} from './reflection-text';

const TODAY = '2026-12-16';
const at = (iso: string) => new Date(iso).getTime();
type Common = Pick<ReflectionStatus, 'enabled' | 'problem' | 'last_made' | 'backlog'>;
const common = (extra: Partial<Common> = {}): Common => ({
  enabled: true,
  problem: null,
  last_made: { day: null, week: null, month: null },
  backlog: {
    waiting: 0,
    making: 0,
    failed: 0,
    paused: false,
    stopped: null,
    made: 0,
    total: 0,
    current: null,
  },
  ...extra,
});
const idle = (extra: Partial<Common> = {}): ReflectionStatus => ({
  ...common(extra),
  state: 'idle',
});
const next = (current: boolean): ReflectionNext => ({
  reflection_id: 'reflection:day:2026-12-15',
  date: '2026-12-15',
  current,
  items: [],
});

describe('"Updated <day>"', () => {
  it('shows when it was made again on a later day', () => {
    expect(updatedLabel(at('2026-12-15T01:04:00'), at('2026-12-16T09:00:00'))).toBe('Updated Wed');
  });

  it('is quiet on the day it was first made, and when either time is unknown', () => {
    expect(updatedLabel(at('2026-12-16T01:04:00'), at('2026-12-16T22:00:00'))).toBeNull();
    expect(updatedLabel(null, at('2026-12-16T22:00:00'))).toBeNull();
    expect(updatedLabel(at('2026-12-16T01:04:00'), null)).toBeNull();
  });
});

describe('the small print on Home', () => {
  it('says it is reflecting while yesterday’s is not there yet', () => {
    expect(
      homeNote(
        {
          ...common(),
          state: 'making',
          kind: 'day',
          start_date: '2026-12-15',
          done: 0,
          total: 1,
          step: 1,
          of: 1,
          target: { kind: 'day', start_date: '2026-12-15' },
        },
        next(false),
        TODAY,
      ),
    ).toEqual({
      kind: 'making',
      text: 'Reflecting on yesterday…',
    });
  });

  it('says nothing while a Week is made behind yesterday’s Next', () => {
    expect(
      homeNote(
        {
          ...common(),
          state: 'making',
          kind: 'week',
          start_date: '2026-12-07',
          done: 8,
          total: 9,
          step: 1,
          of: 1,
          target: { kind: 'week', start_date: '2026-12-07' },
        },
        next(true),
        TODAY,
      ),
    ).toBeNull();
  });

  it('says Reflections are being made, with the count, while an older Day is made and yesterday’s Next is not there', () => {
    expect(
      homeNote(
        {
          ...common(),
          state: 'making',
          kind: 'day',
          start_date: '2026-12-10',
          done: 2,
          total: 9,
          step: 1,
          of: 1,
          target: { kind: 'day', start_date: '2026-12-10' },
        },
        next(false),
        TODAY,
      ),
    ).toEqual({ kind: 'making', text: 'Making your Reflections · 3 of 9' });
    expect(
      homeNote(
        {
          ...common(),
          state: 'making',
          kind: 'day',
          start_date: '2026-12-10',
          done: 2,
          total: 9,
          step: 1,
          of: 1,
          target: { kind: 'day', start_date: '2026-12-10' },
        },
        null,
        TODAY,
      )?.text,
    ).toBe('Making your Reflections · 3 of 9');
  });

  it('says it is waiting for the Provider, with Try now', () => {
    expect(
      homeNote(
        { ...common(), state: 'waiting', provider_name: 'Local AI Wrapper' },
        next(false),
        TODAY,
      ),
    ).toEqual({
      kind: 'waiting',
      text: 'Waiting for Local AI Wrapper',
      provider: 'Local AI Wrapper',
    });
  });

  it('is quiet when all is well', () => {
    expect(homeNote(idle(), next(true), TODAY)).toBeNull();
    expect(homeNote(null, null, TODAY)).toBeNull();
  });
});

describe('the status line in AI Settings', () => {
  const now = new Date('2026-12-16T10:00:00');

  it('says what was made last, by day and time', () => {
    const status = idle({
      last_made: {
        day: at('2026-12-16T01:04:00'),
        week: at('2026-12-14T01:10:00'),
        month: null,
      },
    });
    expect(settingsStatus(status, now, '24h')).toBe(
      'Yesterday made today 01:04 · Last week made Mon 01:10',
    );
  });

  it('names yesterday, and the date once it is a week back', () => {
    const status = idle({
      last_made: {
        day: at('2026-12-15T22:55:00'),
        week: at('2026-12-09T01:10:00'),
        month: at('2026-11-02T01:10:00'),
      },
    });
    expect(settingsStatus(status, now, '24h')).toBe(
      'Yesterday made yesterday 22:55 · Last week made Wed 9 Dec · Last month made Mon 2 Nov',
    );
  });

  it('reads a 12 hour clock', () => {
    const status = idle({ last_made: { day: at('2026-12-16T13:05:00'), week: null, month: null } });
    expect(settingsStatus(status, now, '12h')).toBe('Yesterday made today 1:05 PM');
  });

  it('says what is happening before what was made', () => {
    expect(
      settingsStatus(
        {
          ...common(),
          state: 'making',
          kind: 'day',
          start_date: '2026-12-15',
          done: 0,
          total: 1,
          step: 1,
          of: 1,
          target: { kind: 'day', start_date: '2026-12-15' },
        },
        now,
        '24h',
      ),
    ).toBe('Reflecting on Tue 15 Dec…');
    expect(
      settingsStatus({ ...common(), state: 'waiting', provider_name: 'Claude' }, now, '24h'),
    ).toBe('Waiting for Claude');
  });

  it('says why the last try failed', () => {
    expect(settingsStatus(idle({ problem: 'The Model was not found.' }), now, '24h')).toBe(
      'The Model was not found.',
    );
  });

  it('says nothing is made yet, and when Reflections are off', () => {
    expect(settingsStatus(idle(), now, '24h')).toBe('Nothing made yet');
    expect(settingsStatus(idle({ enabled: false }), now, '24h')).toBe('Off');
  });
});

describe('the Entry a Next item is about', () => {
  const sources = [
    { id: 'e1', module: 'journal', title: 'x', date: '2026-12-13' },
    { id: 't1', module: 'todo', title: 'y', date: null },
  ];
  const item = (id: string): NextItem => ({
    kind: 'intention',
    line: 'l',
    source_id: id,
    source_module: 'journal',
  });

  it('is the Page of the Source with its id, else unknown', () => {
    expect(entryDateOf(item('e1'), sources)).toBe('2026-12-13');
    expect(entryDateOf(item('e9'), sources)).toBeNull();
  });
});

describe('Ask about this', () => {
  it('starts the question with the period', () => {
    expect(askAboutText('day', '2026-12-15')).toBe('About my Reflection for Tue 15 Dec: ');
    expect(askAboutText('month', '2026-11-01')).toBe('About my Reflection for November 2026: ');
  });
});

describe('Copy as Markdown', () => {
  const reflection: Pick<Reflection, 'kind' | 'start_date' | 'verdict' | 'body' | 'next'> = {
    kind: 'day',
    start_date: '2026-12-15',
    verdict: 'A quiet day that ended well.',
    body: 'You wrote twice.\n\nYou finished the passport.',
    next: [
      { kind: 'win', line: 'Keep walking.' },
      { kind: 'slipping', line: 'Call HDFC' },
      { kind: 'slipping', line: 'Pay rent' },
    ],
  };

  it('is the period, the verdict, the body and Next in groups', () => {
    expect(reflectionMarkdown(reflection)).toBe(
      [
        '# Reflection: Tue 15 Dec',
        '',
        '**A quiet day that ended well.**',
        '',
        'You wrote twice.\n\nYou finished the passport.',
        '',
        '## Next',
        '',
        '### Slipping',
        '',
        '- Call HDFC',
        '- Pay rent',
        '',
        '### Keep it going',
        '',
        '- Keep walking.',
        '',
      ].join('\n'),
    );
  });

  it('leaves Next out when there is none', () => {
    expect(reflectionMarkdown({ ...reflection, next: [] })).not.toContain('## Next');
  });
});

describe('naming an older Day on Home', () => {
  it('names the weekday within the week', () => {
    expect(olderDayName('2026-12-14', TODAY)).toBe('Monday’s Reflection');
  });
  it('names the date from a week back', () => {
    expect(olderDayName('2026-12-09', TODAY)).toBe('the Reflection for Wed 9 Dec');
  });
});

describe('the status bar on the Reflections tab', () => {
  const making: ReflectionStatus = {
    ...common(),
    state: 'making',
    kind: 'day',
    start_date: '2026-12-10',
    done: 2,
    total: 9,
    step: 1,
    of: 1,
    target: { kind: 'day', start_date: '2026-12-10' },
  };

  it('names the period being made and how far the round has got', () => {
    expect(reflectionsBar(making)).toEqual({
      kind: 'making',
      text: 'Making the Reflection for Thu 10 Dec · 3 of 9',
    });
  });

  it('names the Provider waited for, with Try now', () => {
    expect(
      reflectionsBar({ ...common(), state: 'waiting', provider_name: 'Local AI Wrapper' }),
    ).toEqual({
      kind: 'waiting',
      text: 'Waiting for Local AI Wrapper',
      provider: 'Local AI Wrapper',
    });
  });

  it('says nothing of the wait when the Backlog line already says it', () => {
    const waiting = { ...common(), state: 'waiting' as const, provider_name: 'Local AI Wrapper' };
    const withBacklog = {
      ...waiting,
      backlog: { ...waiting.backlog, waiting: 3, total: 3 },
    };
    expect(reflectionsBar(withBacklog)).toBeNull();
    // A paused Backlog does not say it, so the page still does.
    expect(
      reflectionsBar({ ...withBacklog, backlog: { ...withBacklog.backlog, paused: true } }),
    ).toEqual({
      kind: 'waiting',
      text: 'Waiting for Local AI Wrapper',
      provider: 'Local AI Wrapper',
    });
  });

  it('shows the problem when stuck, and nothing when idle or off', () => {
    expect(reflectionsBar(idle({ problem: 'The key was rejected.' }))).toEqual({
      kind: 'problem',
      text: 'The key was rejected.',
    });
    expect(reflectionsBar(idle())).toBeNull();
    expect(reflectionsBar(null)).toBeNull();
    expect(reflectionsBar({ ...making, enabled: false })).toBeNull();
  });
});

describe('the Backlog line', () => {
  const backlog = (extra: Partial<ReflectionStatus['backlog']> = {}) => ({
    ...common().backlog,
    ...extra,
  });

  it('says nothing when there is nothing queued', () => {
    expect(backlogLine(backlog(), null)).toBeNull();
  });

  it('counts the one being made, with its period and Pause', () => {
    expect(
      backlogLine(
        backlog({
          making: 1,
          waiting: 31,
          made: 3,
          total: 36,
          current: { kind: 'month', start_date: '2026-11-01' },
        }),
        null,
      ),
    ).toEqual({
      text: 'Making 4 of 36 · November 2026',
      short: 'Making 4 of 36 · November 2026',
      action: 'pause',
      busy: true,
    });
  });

  it('says it is paused with what waits, and offers Resume', () => {
    expect(backlogLine(backlog({ paused: true, waiting: 32, made: 4, total: 36 }), null)).toEqual({
      text: 'Backlog paused · 32 waiting',
      short: 'Backlog paused · 32 waiting',
      action: 'resume',
      busy: false,
    });
  });

  it('gives the reason it stopped, and Try again', () => {
    expect(
      backlogLine(
        backlog({
          stopped: 'The Provider is out of quota.',
          failed: 1,
          waiting: 26,
          made: 9,
          total: 36,
        }),
        null,
      ),
    ).toEqual({
      text: 'Made 9 of 36 · stopped: The Provider is out of quota.',
      short: 'Stopped after 9 of 36',
      action: 'retry',
      busy: false,
    });
  });

  it('a pause outranks nothing: paused with nothing waiting shows nothing', () => {
    expect(backlogLine(backlog({ paused: true }), null)).toBeNull();
  });

  it('waits for an unreachable Provider: no spinner, it goes on by itself', () => {
    expect(backlogLine(backlog({ waiting: 1, made: 0, total: 1 }), 'Local AI Wrapper')).toEqual({
      text: 'Backlog waiting for Local AI Wrapper · 1 waiting',
      short: 'Waiting for Local AI Wrapper · 1',
      action: 'pause',
      busy: false,
      waitsForProvider: true,
    });
  });

  it('a stop for a reason that will not mend itself outranks waiting; a pause too', () => {
    expect(backlogLine(backlog({ stopped: 'Bad key.', waiting: 1, total: 1 }), 'X')?.action).toBe(
      'retry',
    );
    expect(backlogLine(backlog({ paused: true, waiting: 1, total: 1 }), 'X')?.action).toBe(
      'resume',
    );
  });
});

describe('the cascade progress', () => {
  const making = (step: number, of: number, kind: 'day' | 'week' = 'day'): ReflectionStatus => ({
    ...common(),
    state: 'making',
    kind,
    start_date: '2026-12-10',
    done: 0,
    total: of,
    step,
    of,
    target: { kind: 'week', start_date: '2026-12-07' },
  });

  it('names the step for the period asked for', () => {
    expect(cascadeProgress(making(3, 7), 'week', '2026-12-07')).toBe('Making Day 3 of 7…');
    expect(cascadeProgress(making(2, 5, 'week'), 'week', '2026-12-07')).toBe('Making Week 2 of 5…');
  });

  it('says nothing for another period, for a lone period, or when idle', () => {
    expect(cascadeProgress(making(3, 7), 'week', '2026-12-14')).toBeNull();
    expect(cascadeProgress(making(1, 1), 'week', '2026-12-07')).toBeNull();
    expect(cascadeProgress(idle(), 'week', '2026-12-07')).toBeNull();
    expect(cascadeProgress(null, 'week', '2026-12-07')).toBeNull();
  });
});

describe('the lines of the page', () => {
  it('So far says when it was read', () => {
    const when = new Date(2026, 11, 17, 14, 20).getTime();
    expect(soFarLabel(when, '24h')).toBe('So far · as of 14:20');
    expect(soFarLabel(when, '12h')).toBe('So far · as of 2:20 PM');
  });

  it('a quiet period says so by its kind', () => {
    expect(quietLine('day')).toBe('Nothing was written or done in this Day.');
    expect(quietLine('month')).toBe('Nothing was written or done in this Month.');
  });
});

describe('smallPrint', () => {
  it('joins what is there with spaces around every dot', () => {
    expect(
      smallPrint({
        working: 'Reflecting again…',
        when: 'So far · as of 13:54',
        model: 'claude-haiku',
        provider: 'Local AI Wrapper',
      }),
    ).toBe('Reflecting again… · So far · as of 13:54 · claude-haiku · Local AI Wrapper');
  });

  it('leaves out what is none', () => {
    expect(
      smallPrint({
        working: null,
        when: null,
        model: 'claude-haiku',
        provider: 'Local AI Wrapper',
      }),
    ).toBe('claude-haiku · Local AI Wrapper');
    expect(smallPrint({ working: null, when: 'Updated Thu', model: 'm', provider: 'p' })).toBe(
      'Updated Thu · m · p',
    );
  });
});
