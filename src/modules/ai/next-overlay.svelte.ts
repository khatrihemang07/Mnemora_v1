import type { Handled, NextItem } from '../../lib/ipc/bindings';

/**
 * What the person did with a Next item since it was read, shown at once. A kept Reflection reads
 * its handled state back after every action (the overlay entry is then dropped); a So far is not
 * kept, so its overlay entry is the only place the handling lives while the page is open.
 * `null` is "taken back".
 */
class HandledOverlay {
  #held = $state<Record<string, Handled | null>>({});

  set(key: string, handled: Handled | null): void {
    this.#held = { ...this.#held, [key]: handled };
  }

  forget(key: string): void {
    const { [key]: _gone, ...rest } = this.#held;
    this.#held = rest;
  }

  /** The item's handled state: the overlay's when it has one, else what the item came with. */
  of(item: Pick<NextItem, 'key' | 'handled'>): Handled | null {
    const key = item.key;
    if (key && key in this.#held) return this.#held[key] ?? null;
    return item.handled ?? null;
  }
}

export const handledOverlay = new HandledOverlay();
