import BookOpen from '~icons/lucide/book-open';
import MessageSquare from '~icons/lucide/message-square';
import Sparkles from '~icons/lucide/sparkles';
import SquarePen from '~icons/lucide/square-pen';
import { keyLabel } from '../../lib/module-key';
import { isMac } from '../../lib/platform';
import type { ModuleContext, ModuleManifest } from '../../lib/router';
import { aiActivityKinds, aiActivityRestore } from './activity-kinds';
import { aiRequests } from './ai-requests.svelte';
import { aiLinkPath } from './links';

/** On the AI page itself: `isActive` also holds on its sub-page, Reflections, which has its own keys. */
const onAiPage = (ctx: ModuleContext) => ctx.isActive('/ai') && !ctx.isActive('/ai/reflections');

/** The AI Module: off until the person turns it on (Settings ▸ Modules). Read-only. */
export const aiManifest: ModuleManifest = {
  id: 'ai',
  name: 'AI',
  description: 'Ask questions about your Journal and Tasks.',
  icon: Sparkles,
  accentVar: '--hue-ai',
  activityKinds: aiActivityKinds,
  activityRestore: aiActivityRestore,
  routes: [
    { path: '/ai', component: () => import('./AiPage.svelte') },
    { path: '/ai/reflections', component: () => import('./ReflectionsPage.svelte') },
  ],
  resumeParams: ['conversation'],
  nav: { order: 40 },
  // Reflections is a page of this Module and its own stop in the nav, just before AI.
  extraNav: [
    {
      id: 'ai-reflections',
      label: 'Reflections',
      icon: BookOpen,
      path: '/ai/reflections',
      order: 39,
      resumeParams: ['kind', 'date'],
    },
  ],
  defaultEnabled: false,
  // A row of Activity opens its Conversation (mnemora://ai?conversation=‹id›) or Reflection (?reflection=‹id›, which opens the Reflections page).
  openLink: (url) => aiLinkPath(url),
  // Next, right after the greeting; ReflectionsHost keeps the Reflections loop running while AI is on.
  homeCard: () => import('./HomeCard.svelte'),
  homeCardFirst: true,
  overlay: () => import('./ReflectionsHost.svelte'),
  // ⌥R opens Reflections and ⌥A opens AI, from anywhere. C and / act only on the AI page: C copies a focused Journal Entry, and / searches the page it is on.
  moduleKeys: [
    { key: 'a', navId: 'ai', goto: 'AI', run: (ctx) => ctx.navigate('/ai') },
    {
      key: 'r',
      navId: 'ai-reflections',
      goto: 'Reflections',
      run: (ctx) => ctx.navigate('/ai/reflections'),
    },
  ],
  bareKeys: [
    { key: 'c', when: onAiPage, run: () => aiRequests.request('new') },
    { key: '/', when: onAiPage, run: () => aiRequests.request('composer') },
  ],
  paletteActions: [
    {
      id: 'ask',
      label: 'Ask AI',
      icon: Sparkles,
      shortcut: keyLabel({ key: 'a' }, isMac),
      run: (ctx) => {
        aiRequests.request('composer');
        ctx.navigate('/ai');
      },
    },
    {
      id: 'open-reflections',
      label: 'Open Reflections…',
      icon: BookOpen,
      shortcut: keyLabel({ key: 'r' }, isMac),
      run: (ctx) => ctx.navigate('/ai/reflections'),
    },
    {
      id: 'new-conversation',
      label: 'New Conversation',
      icon: SquarePen,
      shortcut: 'C',
      run: (ctx) => {
        aiRequests.request('new');
        ctx.navigate('/ai');
      },
    },
    {
      id: 'open-conversation',
      label: 'Open Conversation…',
      icon: MessageSquare,
      run: (ctx) => {
        aiRequests.request('history');
        ctx.navigate('/ai');
      },
    },
  ],
  settingsSection: {
    label: 'AI',
    icon: Sparkles,
    component: () => import('./ProviderSettings.svelte'),
  },
};
