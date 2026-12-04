import type { RoutePath } from '../../lib/router';

/** Where a link `mnemora://ai?conversation=‹id›` goes: the AI page with that Conversation shown. A link with no Conversation opens the AI page. */
export function aiLinkPath(url: URL): RoutePath {
  const id = url.searchParams.get('conversation');
  return id ? `/ai?conversation=${encodeURIComponent(id)}` : '/ai';
}
