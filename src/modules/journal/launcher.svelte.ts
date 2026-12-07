/** What the shell asked the Journal to do from outside it (⌘N, ⌘K, the Home card). */
export type JournalRequest = 'compose' | 'go-to-date';

/** A request made before the Journal is showing waits here; the Journal takes it once it is. */
class Launcher {
  pending = $state<JournalRequest | null>(null);
  /** A Page (and maybe an Entry on it) to scroll to and flash: a link from Activity's Open. */
  reveal = $state<{ date: string; entry: string | null } | null>(null);
}
export const launcher = new Launcher();

/** Open the composer on Today, focused. */
export const requestCompose = () => {
  launcher.pending = 'compose';
};

/** Open the Journal's calendar. */
export const requestGoToDate = () => {
  launcher.pending = 'go-to-date';
};

/** Scroll the feed to a Page, and flash the Entry on it when one is named. */
export const requestReveal = (date: string, entry: string | null) => {
  launcher.reveal = { date, entry };
};

/**
 * Whether the Journal opens on Today by itself. A return visit leaves the feed where it was left
 * (the shell restores it); the first visit, or any explicit request (new entry, a reveal), lands.
 */
export const landsOnOpen = (remembered: boolean, requested: boolean): boolean =>
  !remembered || requested;
