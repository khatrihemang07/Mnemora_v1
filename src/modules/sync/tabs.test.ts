import { describe, expect, it, vi } from 'vitest';
import { buildRoutes } from '../../lib/router/routes';
import { syncManifest } from './manifest';
import { neighbourTab, pathForTab, SYNC_TABS, tabForPath, tabsWithCounts } from './tabs';

vi.mock('../../lib/router/url-param', () => ({
  urlParam: { get: () => null, set: () => {}, delete: () => {} },
}));

describe('tab routing', () => {
  it('gives every tab its own address', () => {
    expect(SYNC_TABS.map((t) => t.path)).toEqual(['/sync', '/sync/conflicts', '/sync/log']);
  });

  it('shows the Needs you count on Conflicts only', () => {
    expect(tabsWithCounts(2).map((t) => [t.value, t.count])).toEqual([
      ['devices', undefined],
      ['conflicts', 2],
      ['log', undefined],
    ]);
  });

  it('reads the tab from the address', () => {
    expect(tabForPath('/sync')).toBe('devices');
    expect(tabForPath('/sync/conflicts')).toBe('conflicts');
    expect(tabForPath('/sync/log')).toBe('log');
  });

  it('calls the third tab the Sync log', () => {
    expect(SYNC_TABS.map((t) => t.label)).toEqual(['Devices', 'Conflicts', 'Sync log']);
  });

  it('keeps Compare under Conflicts', () => {
    expect(tabForPath('/sync/conflicts/abc')).toBe('conflicts');
  });

  it('falls back to Devices for an address it does not know', () => {
    expect(tabForPath('/sync/nowhere')).toBe('devices');
    expect(tabForPath('/')).toBe('devices');
  });

  it('round-trips every tab through its address', () => {
    for (const t of SYNC_TABS) expect(tabForPath(pathForTab(t.value))).toBe(t.value);
  });

  it('is registered as one route per tab, so Back returns to the previous tab', () => {
    const routes = buildRoutes([syncManifest]);
    expect(Object.keys(routes).sort()).toEqual(
      [...SYNC_TABS.map((t) => t.path), '/sync/conflicts/:id'].sort(),
    );
  });
});

describe('neighbourTab', () => {
  it('walks Devices, Conflicts, Sync log and stops at both ends', () => {
    expect(neighbourTab('devices', 1)).toBe('conflicts');
    expect(neighbourTab('conflicts', 1)).toBe('log');
    expect(neighbourTab('log', 1)).toBeNull();
    expect(neighbourTab('devices', -1)).toBeNull();
    expect(neighbourTab('log', -1)).toBe('conflicts');
  });
});
