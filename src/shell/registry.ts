import { provideActivityModules } from '../lib/activity/modules';
import { activityManifest } from '../modules/activity/manifest';
import { aiManifest } from '../modules/ai/manifest';
import { homeManifest } from '../modules/home/manifest';
import { journalManifest } from '../modules/journal/manifest';
import { settingsManifest } from '../modules/settings/manifest';
import { syncManifest } from '../modules/sync/manifest';
import { todoManifest } from '../modules/todo/manifest';

/** Every Module is registered here, and only here. */
export const modules = [
  homeManifest,
  journalManifest,
  todoManifest,
  aiManifest,
  activityManifest,
  syncManifest,
  settingsManifest,
];

// What Activity needs of every Module (name, hue, kind glyphs, Restore) comes from the manifests.
provideActivityModules(modules);
