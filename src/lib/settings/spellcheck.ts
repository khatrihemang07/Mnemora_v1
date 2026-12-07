import { createQuery } from '@tanstack/svelte-query';
import { deviceQuery } from './queries';

/**
 * The Spellcheck Device setting, for text fields. Call it while a component initialises (it uses
 * `createQuery`); read `.on`, which is true until the setting has loaded.
 */
export function useSpellcheck(): { readonly on: boolean } {
  const device = createQuery(() => deviceQuery);
  return {
    get on() {
      return device.data?.spellcheck ?? true;
    },
  };
}
