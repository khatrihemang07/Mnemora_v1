import Settings from '~icons/lucide/settings';
import type { ModuleManifest } from '../../lib/router';
import { settingsNav } from './settings-nav.svelte';

export const settingsManifest: ModuleManifest = {
  id: 'settings',
  name: 'Settings',
  icon: Settings,
  accentVar: '--hue-settings',
  // A changed Setting reads with the gear.
  activityKinds: { settings: Settings },
  routes: [{ path: '/settings', component: () => import('./SettingsPage.svelte') }],
  nav: { order: 100, placement: 'bottom' },
  required: true,
  // ⌘, (Ctrl+, off a Mac) opens Settings from anywhere. ? opens Settings on Keyboard shortcuts
  // (desktop only; the section is skipped on a phone).
  moduleKeys: [
    {
      key: ',',
      mod: 'primary',
      navId: 'settings',
      goto: 'Settings',
      run: (ctx) => ctx.navigate('/settings'),
    },
  ],
  bareKeys: [
    {
      key: '?',
      run: (ctx) => {
        settingsNav.section = 'shortcuts';
        ctx.navigate('/settings');
      },
    },
  ],
};
