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

/** The AI page on its Reflections tab with one Reflection open (`/ai?tab=reflections&reflection=‹id›`). */
export function reflectionPath(id: string): RoutePath {
  return `/ai?tab=reflections&reflection=${encodeURIComponent(id)}`;
}
