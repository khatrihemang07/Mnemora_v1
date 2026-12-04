import History from '~icons/lucide/history';
import type { ModuleManifest } from '../../lib/router';
import { requestActivitySearch } from './launcher.svelte';

/**
 * The Activity Module: always on. Every Module's actions on one page, newest first, the same on every
 * device. The `history` glyph in the neutral Settings hue (the page belongs to no one Module).
 */
export const activityManifest: ModuleManifest = {
  id: 'activity',
  name: 'Activity',
  description: 'Everything done in every Module, on every device.',
  icon: History,
  accentVar: '--hue-settings',
  routes: [{ path: '/activity', component: () => import('./ActivityPage.svelte') }],
  // After AI, before the bottom group (Sync, Settings). On the phone it sits under More, and can be
  // added to the tab bar in Settings like any other Module.
  nav: { order: 50 },
  required: true,
  homeCard: () => import('./HomeCard.svelte'),
  // G then Y goes to Activity from anywhere (the shell's chord; Todo lets the Y through).
  // `/` opens the search view while Activity is on screen (as in the Journal).
  bareKeys: [
    { key: 'y', after: 'g', run: (ctx) => ctx.navigate('/activity') },
    { key: '/', when: (ctx) => ctx.isActive('/activity'), run: () => requestActivitySearch() },
  ],
  paletteActions: [
    {
      id: 'open',
      label: 'Open Activity',
      icon: History,
      shortcut: 'G Y',
      run: (ctx) => ctx.navigate('/activity'),
    },
  ],
};
