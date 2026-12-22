import { describe, expect, it } from 'vitest';
import {
  barHairline,
  bigTitleOut,
  pageHeader,
  topBarTitleCentred,
  topBarTitleShown,
} from './page-header.svelte';

describe('pageHeader', () => {
  it('shows the latest page and clears on release', () => {
    const release = pageHeader.set({ title: 'Home' });
    expect(pageHeader.current?.title).toBe('Home');
    release();
    expect(pageHeader.current).toBeNull();
  });

  it('keeps a newer page when an older one releases late', () => {
    const releaseHome = pageHeader.set({ title: 'Home' });
    const releaseSettings = pageHeader.set({ title: 'Settings' });
    releaseHome();
    expect(pageHeader.current?.title).toBe('Settings');
    releaseSettings();
    expect(pageHeader.current).toBeNull();
  });
});

describe('pageHeader.env', () => {
  it('starts unknown and holds what the shell sets', () => {
    expect(pageHeader.env).toBeNull();
    pageHeader.env = 'sandbox';
    expect(pageHeader.env).toBe('sandbox');
    pageHeader.env = null;
  });
});

describe('topBarTitleShown', () => {
  it('always shows the title of a page with no big title of its own', () => {
    expect(topBarTitleShown(undefined)).toBe(true);
  });
  it("shows it only once the page's big title has scrolled out", () => {
    expect(topBarTitleShown(false)).toBe(false);
    expect(topBarTitleShown(true)).toBe(true);
  });
});

describe('topBarTitleCentred', () => {
  it('centres the collapsed title of a page with a big title of its own', () => {
    expect(topBarTitleCentred(false)).toBe(true);
    expect(topBarTitleCentred(true)).toBe(true);
  });
  it('leaves a page without one left-aligned', () => {
    expect(topBarTitleCentred(undefined)).toBe(false);
  });
});

describe('barHairline', () => {
  it('shows only once content has scrolled under the bar', () => {
    expect(barHairline(0)).toBe(false);
    expect(barHairline(1)).toBe(true);
    expect(barHairline(240)).toBe(true);
  });
  it('ignores the sub-pixel rest of an overscroll or a rounding', () => {
    expect(barHairline(0.4)).toBe(false);
    expect(barHairline(-12)).toBe(false);
  });
});

describe('bigTitleOut', () => {
  it('hands over to the top bar once less than half of the big title shows, and back again', () => {
    expect(bigTitleOut(1)).toBe(false);
    expect(bigTitleOut(0.5)).toBe(false);
    expect(bigTitleOut(0.49)).toBe(true);
    expect(bigTitleOut(0)).toBe(true);
  });
});
