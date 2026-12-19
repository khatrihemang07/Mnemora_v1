import type { Page } from '../../lib/ipc/bindings';

/** How close to the end of the feed still counts as being at it, in px. */
export const END_TOLERANCE_PX = 24;
/** An announced change that no refetch has answered by now is forgotten (ms). */
const ANNOUNCE_TTL_MS = 15_000;

/**
 * Whether the view sits at the end of the feed: its bottom is within `END_TOLERANCE_PX` of the
 * last row's end. `total` is the list's full height, which includes `endPad`, the room kept after
 * the last row (it is not content).
 */
export function isAtEnd(
  scrollTop: number,
  viewportHeight: number,
  total: number,
  endPad: number,
): boolean {
  return scrollTop + viewportHeight >= total - endPad - END_TOLERANCE_PX;
}

/** The ids on `page` that were not there before, in Page order, leaving out the ones in `ignore`. */
export function arrivedIds(
  before: ReadonlySet<string>,
  page: Page | undefined,
  ignore: readonly (string | null)[],
): string[] {
  return (page?.entries ?? [])
    .filter((e) => !before.has(e.id) && !ignore.includes(e.id))
    .map((e) => e.id);
}

/** Changes when an Entry joins, leaves or is edited on the Page: what changes its height. */
export function pageSignature(page: Page | undefined): string {
  return (page?.entries ?? []).map((e) => `${e.id}:${e.updated_at}`).join('|');
}

/** Like `pageSignature`, over every loaded Page: changes when any of them gains, loses or edits an Entry. */
export function pagesSignature(pages: readonly Page[]): string {
  return pages.map((p) => `${p.date}[${pageSignature(p)}]`).join(';');
}

/** The ids still unseen: those not in view yet and still on the feed. */
export function unseenAfterScroll(
  unseen: readonly string[],
  inView: (id: string) => boolean,
  onFeed: (id: string) => boolean,
): string[] {
  return unseen.filter((id) => onFeed(id) && !inView(id));
}

/** What a change from another device did to the loaded Pages. */
export interface RemoteLanding {
  /** New Entries on Today not yet seen (empty for an edit or a change on another day). */
  arrived: string[];
  /** The view was at the end before the change, so it should follow the end. */
  follow: boolean;
}

/**
 * Tells a change from another device from this device's own writes. The Rust event
 * (`journalChangedEvent`) is announced when sync applied a change; the data refetch lands a moment
 * later. `announce` snapshots the loaded Pages and whether the view was at the end at that moment;
 * `land` compares the refetched Pages with the snapshot. Writes made here never announce, so they
 * never land as remote.
 */
export class RemoteWatch {
  #seen: {
    at: number;
    ids: Set<string>;
    today: string;
    all: string;
    atEnd: boolean;
  } | null = null;

  /** Another device changed Journal data. A second announcement keeps the first snapshot. */
  announce(pages: readonly Page[], todayDate: string, atEnd: boolean, now: number): void {
    const today = pages.find((p) => p.date === todayDate);
    this.#seen ??= {
      at: now,
      ids: new Set((today?.entries ?? []).map((e) => e.id)),
      today: pageSignature(today),
      all: pagesSignature(pages),
      atEnd,
    };
  }

  /**
   * The refetched Pages (`ignore`: Entries this device is writing). Null when nothing was announced,
   * no loaded Page changed, the change is on another day while the view was not at the end, or a
   * refetch is still running (`fetching`: wait for it). At the end any loaded Page's change follows
   * the end; `arrived` still holds only Today's new Entries.
   */
  land(
    pages: readonly Page[],
    todayDate: string,
    ignore: readonly (string | null)[],
    now: number,
    fetching = false,
  ): RemoteLanding | null {
    const seen = this.#seen;
    if (!seen) return null;
    const changed = pagesSignature(pages) !== seen.all;
    if (!changed && fetching && now - seen.at <= ANNOUNCE_TTL_MS) return null;
    this.#seen = null;
    if (!changed || now - seen.at > ANNOUNCE_TTL_MS) return null;
    const today = pages.find((p) => p.date === todayDate);
    if (!seen.atEnd && pageSignature(today) === seen.today) return null;
    return { arrived: arrivedIds(seen.ids, today, ignore), follow: seen.atEnd };
  }
}
