import { describe, expect, it } from 'vitest';
import { claimEntrance, type Entrance } from './stroke-pager';

const owed: Entrance = { key: 'tabs:log', axis: 'x', from: 300, at: 1000 };

describe('claimEntrance', () => {
  it('goes to the remount that shows the step’s destination', () => {
    expect(claimEntrance(owed, { key: 'tabs:log', axis: 'x' }, 1200)).toBe(owed);
  });
  it('is not played by a same-id mount of another destination', () => {
    expect(claimEntrance(owed, { key: 'tabs:devices', axis: 'x' }, 1200)).toBeNull();
  });
  it('is not played on another axis', () => {
    expect(claimEntrance(owed, { key: 'tabs:log', axis: 'y' }, 1200)).toBeNull();
  });
  it('lapses after 1500 ms', () => {
    expect(claimEntrance(owed, { key: 'tabs:log', axis: 'x' }, 2500)).toBeNull();
  });
  it('is nothing when nothing is owed', () => {
    expect(claimEntrance(null, { key: 'tabs:log', axis: 'x' }, 1200)).toBeNull();
  });
});
