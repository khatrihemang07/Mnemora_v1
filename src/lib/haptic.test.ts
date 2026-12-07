import { describe, expect, it, vi } from 'vitest';
import { lightTick, TICK_MS } from './haptic';

describe('lightTick', () => {
  it('vibrates briefly', () => {
    const vibrate = vi.fn(() => true);
    lightTick({ vibrate }, undefined);
    expect(vibrate).toHaveBeenCalledWith(TICK_MS);
  });
  it('prefers the native shell tick, which survives a silent ringer', () => {
    const vibrate = vi.fn(() => true);
    const tick = vi.fn();
    lightTick({ vibrate }, { tick });
    expect(tick).toHaveBeenCalledOnce();
    expect(vibrate).not.toHaveBeenCalled();
  });
  it('does nothing without the API, and swallows a refusal', () => {
    expect(() => lightTick({} as Navigator, undefined)).not.toThrow();
    expect(() =>
      lightTick(
        {
          vibrate: () => {
            throw new Error('blocked');
          },
        },
        undefined,
      ),
    ).not.toThrow();
  });
});
