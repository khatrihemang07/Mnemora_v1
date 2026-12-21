import House from '~icons/lucide/house';
import type { ModuleManifest } from '../../lib/router';

export const homeManifest: ModuleManifest = {
  id: 'home',
  name: 'Home',
  icon: House,
  accentVar: '--hue-home',
  routes: [{ path: '/', component: () => import('./HomePage.svelte') }],
  nav: { order: 10 },
  required: true,
  // ⌥H goes Home from anywhere, typing included (ADR 0011).
  moduleKeys: [{ key: 'h', navId: 'home', goto: 'Home', run: (ctx) => ctx.navigate('/') }],
};
