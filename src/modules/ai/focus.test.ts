import { describe, expect, it } from 'vitest';
import { focusIsAdrift, returnFocus } from './focus';

/** A stand-in element that counts the times it was focused. */
function element(isConnected: boolean) {
  const el = {
    isConnected,
    focused: 0,
    focus() {
      el.focused += 1;
    },
  };
  return el;
}

describe('returnFocus', () => {
  it('gives focus back to the opener while it is still on screen', () => {
    const opener = element(true);
    const fallback = element(true);
    returnFocus(opener, fallback);
    expect(opener.focused).toBe(1);
    expect(fallback.focused).toBe(0);
  });

  it('falls back to the question box when the opener has gone', () => {
    const opener = element(false);
    const fallback = element(true);
    returnFocus(opener, fallback);
    expect(opener.focused).toBe(0);
    expect(fallback.focused).toBe(1);
  });

  it('does nothing when there is no opener and no fallback', () => {
    expect(() => returnFocus(null, null)).not.toThrow();
    expect(() => returnFocus(undefined)).not.toThrow();
  });
});

describe('focus adrift', () => {
  const inToast = { closest: (s: string) => (s === '.mnemora-toast' ? {} : null) };
  const inPage = { closest: () => null };
  const body = { closest: () => null };

  it('is adrift on nothing, the page itself, or a toast about to go', () => {
    expect(focusIsAdrift(null, body)).toBe(true);
    expect(focusIsAdrift(body, body)).toBe(true);
    expect(focusIsAdrift(inToast, body)).toBe(true);
  });

  it('is not adrift on anything else the person is using', () => {
    expect(focusIsAdrift(inPage, body)).toBe(false);
  });
});
