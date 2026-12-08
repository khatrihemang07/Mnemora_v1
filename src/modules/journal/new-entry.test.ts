import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ModuleContext } from '../../lib/router';
import { launcher } from './launcher.svelte';
import { newEntry, openJournal } from './new-entry.svelte';

const ctx = (onJournal: boolean) => {
  const navigate = vi.fn();
  const c: ModuleContext = { navigate, isActive: (p) => onJournal && p === '/journal' };
  return { c, navigate };
};

afterEach(() => {
  newEntry.close();
  launcher.pending = null;
});

describe('N (New entry)', () => {
  it('opens the sheet in place off the Journal, without navigating', () => {
    newEntry.request(false);
    expect(newEntry.open).toBe(true);
    expect(launcher.pending).toBeNull();
  });

  it('focuses the docked composer on the Journal, and opens no sheet', () => {
    newEntry.request(true);
    expect(newEntry.open).toBe(false);
    expect(launcher.pending).toBe('focus-composer');
  });

  it('closes again', () => {
    newEntry.request(false);
    newEntry.close();
    expect(newEntry.open).toBe(false);
  });
});

describe('J (Journal)', () => {
  it('goes to the Journal from elsewhere, leaving the composer alone', () => {
    const { c, navigate } = ctx(false);
    openJournal(c);
    expect(navigate).toHaveBeenCalledWith('/journal');
    expect(launcher.pending).toBeNull();
  });

  it('focuses the composer when already on the Journal', () => {
    const { c, navigate } = ctx(true);
    openJournal(c);
    expect(navigate).not.toHaveBeenCalled();
    expect(launcher.pending).toBe('focus-composer');
  });
});
