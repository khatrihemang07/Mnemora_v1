/** The URL parameters of the AI page that say where it is. */
export interface AiParams {
  tab: boolean;
  reflection: boolean;
  conversation: boolean;
}

/**
 * The parameters to drop when the page goes to a new Conversation. A new Conversation started from
 * the Reflections tab keeps the open Reflection, so coming back finds it; "Ask about this" is about
 * that Reflection and takes it along, so the URL and the AI link no longer name it.
 */
export function paramsToClear(
  present: AiParams,
  askAbout: boolean,
): ('tab' | 'reflection' | 'conversation')[] {
  const clear: ('tab' | 'reflection' | 'conversation')[] = [];
  if (present.tab) clear.push('tab');
  if (askAbout && present.reflection) clear.push('reflection');
  if (present.conversation) clear.push('conversation');
  return clear;
}
