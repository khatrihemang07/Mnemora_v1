import { beforeEach, describe, expect, it, vi } from 'vitest';

interface Opts {
  id?: string;
  componentProps?: { parts: unknown[] };
  duration?: number;
  action?: { label: string; onClick: () => void };
  onDismiss?: () => void;
  onAutoClose?: () => void;
}
const { shown, dismissed } = vi.hoisted(() => ({
  shown: [] as { message: string; opts: Opts }[],
  dismissed: [] as string[],
}));
vi.mock('svelte-sonner', () => {
  const show = (message: string, opts: Opts) => void shown.push({ message, opts });
  const dismiss = (id: string) => void dismissed.push(id);
  return { toast: Object.assign(show, { error: show, dismiss }) };
});

import { notify, notifyAction, notifyError, notifyUndo, toastSwipeDirections } from './toast';

const last = () => shown[shown.length - 1] as (typeof shown)[number];
const tasks = (n: number) => `${n} Tasks completed`;
const opts = (extra = {}) => ({ group: 'complete', many: tasks, ...extra });

beforeEach(() => {
  shown.length = 0;
  dismissed.length = 0;
  // Drain any group left by the previous test.
  notify('reset');
  last().opts.onAutoClose?.();
  shown.length = 0;
  dismissed.length = 0;
});

describe('one toast at a time', () => {
  it('gives every toast its own id and dismisses the one on show, so it slides away', () => {
    notify('a');
    notifyError('b');
    notifyAction('c', 'Show', () => {});
    expect(new Set(shown.map((s) => s.opts.id)).size).toBe(3);
    expect(dismissed).toEqual([shown[0]?.opts.id, shown[1]?.opts.id]);
  });

  it('dismisses nothing for the first toast', () => {
    notify('a');
    expect(dismissed).toEqual([]);
  });

  it('keeps the id of a merged group, so the toast updates in place', () => {
    notifyUndo('a', () => {}, opts());
    notifyUndo('b', () => {}, opts());
    expect(shown[1]?.opts.id).toBe(shown[0]?.opts.id);
    expect(dismissed).toEqual([]);
  });

  it('does not dismiss a toast that has already closed', () => {
    notify('a');
    last().opts.onAutoClose?.();
    notify('b');
    expect(dismissed).toEqual([]);
  });
});

describe('rich message', () => {
  it('passes parts to the toast body', () => {
    notifyAction(['Task added to ', { link: 'Inbox', onClick: () => {} }], 'Open', () => {});
    expect(last().opts.componentProps?.parts).toHaveLength(2);
  });
});

describe('one subject', () => {
  it('a repeated change to the same subject is not counted twice', () => {
    const many = (n: number) => `${n} dates updated`;
    notifyUndo('Date updated to Today', () => {}, { group: 'when', many, subject: 't1' });
    notifyUndo('Date updated to Mon 21 Dec', () => {}, { group: 'when', many, subject: 't1' });
    expect(last().message).toBe('Date updated to Mon 21 Dec');
    notifyUndo('Date updated to Today', () => {}, { group: 'when', many, subject: 't2' });
    expect(last().message).toBe('2 dates updated');
  });
});

describe('grouping', () => {
  it('keeps a single action’s own message', () => {
    notifyUndo('Completed “A”', () => {}, opts());
    expect(last().message).toBe('Completed “A”');
  });

  it('merges the same kind into one counted message, restarting the 5s', () => {
    notifyUndo('Completed “A”', () => {}, opts());
    notifyUndo('Completed “B”', () => {}, opts());
    notifyUndo('Completed “C”', () => {}, opts());
    expect(last().message).toBe('3 Tasks completed');
    expect(last().opts.duration).toBe(5000);
    expect(shown).toHaveLength(3);
  });

  it('runs every undo newest first, once', () => {
    const order: string[] = [];
    notifyUndo('a', () => order.push('a'), opts());
    notifyUndo('b', () => order.push('b'), opts());
    notifyUndo('c', () => order.push('c'), opts());
    last().opts.action?.onClick();
    expect(order).toEqual(['c', 'b', 'a']);
    last().opts.action?.onClick();
    expect(order).toEqual(['c', 'b', 'a']);
  });

  it('starts afresh after an Undo', () => {
    notifyUndo('a', () => {}, opts());
    last().opts.action?.onClick();
    notifyUndo('Completed “B”', () => {}, opts());
    expect(last().message).toBe('Completed “B”');
  });

  it('a different kind replaces the group and drops its Undo', () => {
    const first = vi.fn();
    notifyUndo('a', first, opts());
    notifyUndo('Deleted “B”', () => {}, { group: 'delete', many: (n) => `${n} deleted` });
    last().opts.action?.onClick();
    expect(first).not.toHaveBeenCalled();
    notifyUndo('c', () => {}, opts());
    expect(last().message).toBe('c');
  });

  it('an ungrouped Undo resets the group', () => {
    notifyUndo('a', () => {}, opts());
    notifyUndo('Conversation deleted', () => {});
    notifyUndo('b', () => {}, opts());
    expect(last().message).toBe('b');
  });

  it.each([
    ['an error', () => notifyError('boom')],
    ['a confirmation', () => notify('Copied')],
    ['an action toast', () => notifyAction('x', 'Show', () => {})],
  ])('%s resets the group', (_n, reset) => {
    notifyUndo('a', () => {}, opts());
    reset();
    notifyUndo('b', () => {}, opts());
    expect(last().message).toBe('b');
  });

  it('ends the group when the toast auto-closes', () => {
    notifyUndo('a', () => {}, opts());
    last().opts.onAutoClose?.();
    notifyUndo('b', () => {}, opts());
    expect(last().message).toBe('b');
  });

  it('ends the group when the toast is dismissed', () => {
    notifyUndo('a', () => {}, opts());
    last().opts.onDismiss?.();
    notifyUndo('b', () => {}, opts());
    expect(last().message).toBe('b');
  });

  it('ignores a stale close from a toast already replaced by a newer group', () => {
    notifyUndo('a', () => {}, opts());
    const stale = last().opts.onAutoClose;
    notifyUndo('x', () => {}, { group: 'delete', many: (n) => `${n} deleted` });
    stale?.();
    notifyUndo('y', () => {}, { group: 'delete', many: (n) => `${n} deleted` });
    expect(last().message).toBe('2 deleted');
  });
});

describe('counts and destinations', () => {
  const moved = (n: number, where: string | null) =>
    where ? `${n} Tasks moved to ${where}` : `${n} Tasks moved`;

  it('says where when every action went to the same place', () => {
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Mon 7 Dec' });
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Mon 7 Dec' });
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Mon 7 Dec' });
    expect(last().message).toBe('3 Tasks moved to Mon 7 Dec');
  });

  it('leaves the place out when they went to different ones', () => {
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Mon 7 Dec' });
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Today' });
    expect(last().message).toBe('2 Tasks moved');
  });

  it('counts an action that moved several Tasks at once', () => {
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Today', count: 3 });
    notifyUndo('m', () => {}, { group: 'move', many: moved, where: 'Today', count: 2 });
    expect(last().message).toBe('5 Tasks moved to Today');
  });
});

describe('toastSwipeDirections', () => {
  it('leaves the desktop to sonner own mouse drag', () => {
    expect(toastSwipeDirections(false, false)).toBeUndefined();
    expect(toastSwipeDirections(false, true)).toBeUndefined();
  });
  it('lets a phone toast go sideways or towards its own edge', () => {
    expect(toastSwipeDirections(true, false)).toEqual(['left', 'right', 'bottom']);
    expect(toastSwipeDirections(true, true)).toEqual(['left', 'right', 'top']);
  });
});

describe('a quoted name with words after it', () => {
  it('is the part that gives way, so the count after it stays', () => {
    notifyUndo('Deleted “QA beta SAVED” and 3 sub-tasks', () => {});
    expect(last().opts.componentProps?.parts).toEqual([
      'Deleted “',
      { cut: 'QA beta SAVED' },
      '” and 3 sub-tasks',
    ]);
  });

  it('takes only the first of two names', () => {
    notify('Moved “A” to “Home”');
    expect(last().opts.componentProps?.parts).toEqual(['Moved “', { cut: 'A' }, '” to “Home”']);
  });

  it('leaves a message that ends with the name as it is', () => {
    notify('Completed “Pack”');
    expect(last().message).toBe('Completed “Pack”');
  });
});
