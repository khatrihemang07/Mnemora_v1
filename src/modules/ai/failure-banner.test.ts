import { describe, expect, it } from 'vitest';
import type { Failure } from '../../lib/ipc/bindings';
import failures from '../../lib/ipc/fixtures/ai-failures.json';
import { failureBanner, retryConfirmText, retryNeedsConfirm } from './failure-banner';

describe('the failure banners', () => {
  it.each(failures)('gives $kind a banner with actions', ({ kind }) => {
    const banner = failureBanner(kind as Failure);
    expect(banner.title.length).toBeGreaterThan(0);
    expect(banner.actions.length).toBeGreaterThan(0);
  });

  it('offers Try again to offline and interrupted answers', () => {
    expect(failureBanner('offline')).toMatchObject({ tone: 'warning', actions: ['retry'] });
    expect(failureBanner('interrupted').actions).toEqual(['retry']);
  });

  it('offers Branch from earlier first, then a new Conversation, when a Conversation is too long', () => {
    expect(failureBanner('too_long')).toMatchObject({
      tone: 'warning',
      actions: ['branch_from_earlier', 'new_conversation'],
    });
  });

  it('points a model problem at the Model, and a connection problem at the Provider', () => {
    expect(failureBanner('model_unavailable').actions).toEqual(['change_model']);
    expect(failureBanner('unreachable').actions).toEqual(['retry', 'change_provider']);
  });

  it('never repeats the title in the sentence under it', () => {
    for (const { kind, message } of failures) {
      const title = failureBanner(kind as Failure).title.toLowerCase();
      expect(message.toLowerCase().startsWith(title), kind).toBe(false);
    }
  });
});

describe('Try again after a Run that made changes', () => {
  it('asks first only when the Run already changed something', () => {
    expect(retryNeedsConfirm(0)).toBe(false);
    expect(retryNeedsConfirm(1)).toBe(true);
    expect(retryNeedsConfirm(3)).toBe(true);
  });

  it('says how many changes were made', () => {
    expect(retryConfirmText(1)).toBe('This Run already made 1 change. Try again anyway?');
    expect(retryConfirmText(2)).toBe('This Run already made 2 changes. Try again anyway?');
  });
});
