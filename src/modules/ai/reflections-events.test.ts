import { QueryClient, QueryObserver } from '@tanstack/svelte-query';
import { describe, expect, it } from 'vitest';
import type { AiReflectionsEvent, ReflectionStatus } from '../../lib/ipc/bindings';
import { aiKeys } from './queries';
import { applyReflectionsEvent, refreshReflections } from './reflections-events';

const idle = { state: 'idle', enabled: true } as unknown as ReflectionStatus;
const making = (step: number) =>
  ({ state: 'making', enabled: true, step, of: 3 }) as unknown as ReflectionStatus;

describe('the Reflections status', () => {
  it('is not overwritten by an older answer when a made Reflection refreshes the queries', async () => {
    const client = new QueryClient();
    // Whatever the backend read when the status was asked for, a moment before the event.
    const readEarlier = making(1);
    const observer = new QueryObserver(client, {
      queryKey: aiKeys.reflectionStatus,
      queryFn: async () => readEarlier,
    });
    const stop = observer.subscribe(() => {});
    await new Promise((r) => setTimeout(r, 0));
    const event: AiReflectionsEvent = {
      status: idle,
      made: { kind: 'day', start_date: '2026-12-15', updated: false },
    };
    applyReflectionsEvent(client, event);
    await new Promise((r) => setTimeout(r, 10));
    expect(client.getQueryData(aiKeys.reflectionStatus)).toEqual(idle);
    stop();
  });

  it('is left out when the Reflection queries are refreshed, the rest is not', async () => {
    const client = new QueryClient();
    let kept = 0;
    const settings = new QueryObserver(client, {
      queryKey: aiKeys.reflectionSettings,
      queryFn: async () => ++kept,
    });
    const stop = settings.subscribe(() => {});
    await new Promise((r) => setTimeout(r, 0));
    await refreshReflections(client);
    expect(kept).toBe(2);
    stop();
  });
});
