import { type BareKeyScene, bareKeyFires } from '../../lib/bare-key';

/** What a key does on the Reflections page. */
export type ReflectionKey = 'back' | 'forward' | 'day' | 'week' | 'month' | 'today' | 'picker';

const KEYS: readonly (readonly [string, ReflectionKey])[] = [
  ['ArrowLeft', 'back'],
  ['ArrowRight', 'forward'],
  ['d', 'day'],
  ['w', 'week'],
  ['m', 'month'],
  ['.', 'today'],
  ['/', 'picker'],
];

/**
 * The page's own keys, under the bare-key rule (ADR 0011): never while typing, with a menu, sheet
 * or dialog open, with a modifier, or held down. The caller runs only the page that is on screen.
 */
export function reflectionKey(e: KeyboardEvent, scene: BareKeyScene): ReflectionKey | null {
  return KEYS.find(([key]) => bareKeyFires(e, key, scene))?.[1] ?? null;
}
