import { getContext, type Snippet, setContext } from 'svelte';
import { urlParam } from './url-param';

const KEY = Symbol('page-slot');

export interface PageSlotSource {
  moduleId: () => string | undefined;
  /** Whether this page is the one on screen (a neighbour mid-drag is not). */
  active: () => boolean;
  pathname: () => string;
  /** The page's query, without the `?`. */
  search: () => string;
  /** Where the page's scroller `key` was left, if it was (see `PageScrollStore`). */
  savedScroll?: (key: string) => number | null;
}

/**
 * What one page knows about the place it is drawn in. The Module pager can hold a neighbour's page
 * beside the current one, so a page asks its slot, never the router, for its own address, and
 * gates app-wide effects (the header, the + button, back guards) on `active`.
 */
export class PageSlot {
  /** A bar the page pins under its large title on a phone (Todo's view segments). */
  phoneBar = $state.raw<Snippet | null>(null);

  constructor(private readonly source: PageSlotSource) {}

  get moduleId(): string | undefined {
    return this.source.moduleId();
  }
  get active(): boolean {
    return this.source.active();
  }
  get pathname(): string {
    return this.source.pathname();
  }
  get search(): string {
    return this.source.search();
  }

  /**
   * Whether this Module remembers a scroll position for `key`. A page with a default landing (the
   * Journal on Today) asks at setup, before its own scrolling is recorded, and leaves the landing
   * to the restore when it does.
   */
  remembers(key: string): boolean {
    return (this.source.savedScroll?.(key) ?? null) !== null;
  }

  private landings = 0;

  /** How many times the page has put its own scroll position somewhere on purpose. */
  get landingCount(): number {
    return this.landings;
  }

  /**
   * The page is landing its scroller itself (Journal on Today, a reveal, a jump): a restore of the
   * remembered position still running steps aside. Call it where the page scrolls on purpose.
   */
  landed(): void {
    this.landings++;
  }

  /** One query parameter of this page's own address; reactive. */
  param(name: string): string | null {
    return new URLSearchParams(this.search).get(name);
  }

  /** Pin `bar` under the phone title until the returned function runs. */
  setPhoneBar(bar: Snippet): () => void {
    this.phoneBar = bar;
    return () => {
      if (this.phoneBar === bar) this.phoneBar = null;
    };
  }
}

export function providePageSlot(slot: PageSlot): void {
  setContext(KEY, slot);
}

/** Outside a page (tests, overlays): always active, reading the router's own address. */
const detached = new PageSlot({
  moduleId: () => undefined,
  active: () => true,
  pathname: () => window.location.pathname,
  search: () => urlParam.toString(),
});

/** The slot of the page this component belongs to. Call during component setup. */
export function usePageSlot(): PageSlot {
  return getContext<PageSlot | undefined>(KEY) ?? detached;
}
