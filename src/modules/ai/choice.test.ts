import { describe, expect, it } from 'vitest';
import type { ModelUsage, ProviderView } from '../../lib/ipc/bindings';
import { askPlan, type ChoiceSources, effectiveChoice } from './choice';

const provider = (id: string): ProviderView => ({
  id,
  name: id,
  kind: 'wrapper',
  address: 'http://127.0.0.1:8080/v1',
  key_state: 'not_needed',
  created_at: 0,
  updated_at: 0,
  allow_paid: false,
});

const usage = (providerId: string, model: string): ModelUsage => ({
  recent: [{ provider_id: providerId, provider_name: providerId, model, uses: 1, last_used_at: 1 }],
  most_used: [],
});

const base: ChoiceSources = {
  picked: null,
  conversation: null,
  usage: null,
  providers: [provider('mac'), provider('server')],
};

describe('the Model a question starts with', () => {
  it('prefers the Model picked on the page', () => {
    const choice = effectiveChoice({
      ...base,
      picked: { providerId: 'server', model: 'codex-luna' },
      conversation: { providerId: 'mac', model: 'claude-haiku' },
      usage: usage('mac', 'claude-sonnet'),
    });
    expect(choice).toEqual({ providerId: 'server', model: 'codex-luna' });
  });

  it('then uses the open Conversation’s Model', () => {
    const choice = effectiveChoice({
      ...base,
      conversation: { providerId: 'mac', model: 'claude-haiku' },
      usage: usage('server', 'codex-luna'),
    });
    expect(choice).toEqual({ providerId: 'mac', model: 'claude-haiku' });
  });

  it('then the most recently used Model on this device', () => {
    expect(effectiveChoice({ ...base, usage: usage('server', 'codex-luna') })).toEqual({
      providerId: 'server',
      model: 'codex-luna',
    });
  });

  it('is none when nothing usable is known, so the person chooses', () => {
    expect(effectiveChoice(base)).toBeNull();
  });

  it('asks the person when the open Conversation names a Provider this device lacks', () => {
    const choice = effectiveChoice({
      ...base,
      conversation: { providerId: 'phone', model: 'claude-haiku' },
      usage: usage('mac', 'claude-sonnet'),
    });
    expect(choice).toBeNull();
  });

  it('still uses a Model picked on the page when the Conversation names a Provider this device lacks', () => {
    const choice = effectiveChoice({
      ...base,
      picked: { providerId: 'server', model: 'codex-luna' },
      conversation: { providerId: 'phone', model: 'claude-haiku' },
      usage: usage('mac', 'claude-sonnet'),
    });
    expect(choice).toEqual({ providerId: 'server', model: 'codex-luna' });
  });

  it('skips a choice that names a Provider this device no longer has', () => {
    const choice = effectiveChoice({
      ...base,
      picked: { providerId: 'gone', model: 'x' },
      usage: usage('mac', 'claude-haiku'),
    });
    expect(choice).toEqual({ providerId: 'mac', model: 'claude-haiku' });
  });
});

describe('the Model "Ask AI" sends with', () => {
  const reflections = { provider_id: 'server', model: 'codex-luna' };

  it('is the usual one when there is one', () => {
    const picked = { providerId: 'mac', model: 'claude-haiku' };
    expect(askPlan({ ...base, picked }, reflections)).toEqual({ kind: 'send', choice: picked });
  });

  it('falls back to the Model Reflections use', () => {
    expect(askPlan(base, reflections)).toEqual({
      kind: 'send',
      choice: { providerId: 'server', model: 'codex-luna' },
    });
  });

  it('asks the person to choose when no Model is known, and to set up a Provider when there is none', () => {
    expect(askPlan(base, { provider_id: null, model: null })).toEqual({ kind: 'choose' });
    expect(askPlan(base, { provider_id: 'gone', model: 'x' })).toEqual({ kind: 'choose' });
    expect(askPlan({ ...base, providers: [] }, reflections)).toEqual({ kind: 'no_provider' });
  });
});
