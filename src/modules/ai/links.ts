import type { RoutePath } from '../../lib/router';

/**
 * Where a link goes: `mnemora://ai?conversation=‹id›` the AI page with that Conversation shown,
 * `mnemora://ai?reflection=‹id›` the Reflections tab with that Reflection open. A link with neither
 * opens the AI page.
 */
export function aiLinkPath(url: URL): RoutePath {
  const conversation = url.searchParams.get('conversation');
  if (conversation) return `/ai?conversation=${encodeURIComponent(conversation)}`;
  const reflection = url.searchParams.get('reflection');
  return reflection ? reflectionPath(reflection) : '/ai';
}

/**
 * Settings opened on the AI section, the Reflections card scrolled to, lit for a moment, with its
 * switch focused (`section` picks the section, `focus` the card; each is read once and removed).
 */
export const reflectionsSettingsPath: RoutePath = '/settings?section=module-ai&focus=reflections';

/** The AI page on its Reflections tab with one Reflection open (`/ai?tab=reflections&reflection=‹id›`). */
export function reflectionPath(id: string): RoutePath {
  return `/ai?tab=reflections&reflection=${encodeURIComponent(id)}`;
}
