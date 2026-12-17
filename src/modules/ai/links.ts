import type { RoutePath } from '../../lib/router';
import { parseReflectionId } from './reflection-period';

/**
 * Where a link goes: `mnemora://ai?conversation=‹id›` the AI page with that Conversation shown,
 * `mnemora://ai?reflection=‹id›` the Reflections page on that Reflection's kind and date. A link
 * with neither opens the AI page.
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

/** The Reflections page on one Reflection (`/ai/reflections?kind=day&date=2026-12-15`); on its own for an id that is not one. */
export function reflectionPath(id: string): RoutePath {
  const period = parseReflectionId(id);
  return period ? `/ai/reflections?kind=${period.kind}&date=${period.start}` : '/ai/reflections';
}
