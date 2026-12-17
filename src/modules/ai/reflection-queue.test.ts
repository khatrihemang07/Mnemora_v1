import { describe, expect, it, vi } from 'vitest';
import type { PeriodRef } from '../../lib/ipc/bindings';
import { QueueFlow } from './reflection-queue.svelte';

const periods: PeriodRef[] = [
  { kind: 'month', start_date: '2026-10-01' },
  { kind: 'month', start_date: '2026-11-01' },
];

function setup(added = true) {
  const add = vi.fn(async (_: PeriodRef[]) => added);
  const done = vi.fn();
  return { flow: new QueueFlow(add, done), add, done };
}

describe('Make missing in the picker', () => {
  it('queues at once when it is 40 requests or fewer', async () => {
    const { flow, add, done } = setup();
    await flow.ask(periods, 40);
    expect(flow.confirming).toBe(false);
    expect(add).toHaveBeenCalledWith(periods);
    expect(done).toHaveBeenCalledWith(2);
  });

  it('asks first with the count when it is more than 40, and queues nothing yet', async () => {
    const { flow, add } = setup();
    await flow.ask(periods, 57);
    expect(flow.confirming).toBe(true);
    expect(flow.estimate).toBe(57);
    expect(add).not.toHaveBeenCalled();
  });

  it('queues the periods when confirmed', async () => {
    const { flow, add, done } = setup();
    await flow.ask(periods, 57);
    await flow.confirm();
    expect(flow.confirming).toBe(false);
    expect(add).toHaveBeenCalledWith(periods);
    expect(done).toHaveBeenCalledWith(2);
  });

  it('queues nothing when cancelled, and confirming later does nothing either', async () => {
    const { flow, add, done } = setup();
    await flow.ask(periods, 57);
    flow.cancel();
    expect(flow.confirming).toBe(false);
    await flow.confirm();
    expect(add).not.toHaveBeenCalled();
    expect(done).not.toHaveBeenCalled();
  });

  it('does not say it added anything when the Backlog refused', async () => {
    const { flow, done } = setup(false);
    await flow.ask(periods, 3);
    expect(done).not.toHaveBeenCalled();
  });
});
