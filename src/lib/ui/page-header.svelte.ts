import type { Component, Snippet } from 'svelte';
import type { Environment } from '../ipc/bindings';

export interface PageHeaderEntry {
  title: string;
  /** A Module icon shown before the title, tinted with `hue`. */
  icon?: Component<{ class?: string }>;
  /** A Module hue token name, e.g. `--hue-todo`. */
  hue?: string;
  actions?: Snippet;
  /** Also show the top-bar buttons other Modules offer (`topBarAction`), before `actions`. */
  moduleActions?: true;
  /** Replaces the icon and title with the page's own heading (a renamable List title). */
  heading?: Snippet;
  /**
   * Set by a page that draws its own big title (`PageTitle`): whether that title has scrolled out of
   * view. The top bar then shows its small title only once it has. Left out, the top bar always does.
   */
  titleOut?: boolean;
  /** Drawn before the collapsed title in place of `icon` (a List's emoji). */
  glyph?: Snippet;
  /**
   * A grey line under the collapsed title, centred in the top bar (a Task count; Upcoming's month
   * control). Only shown while the title is collapsed (`titleOut`).
   */
  subline?: Snippet;
  /** A ← before the title that returns to the page you came from. */
  back?: { label: string; onclick: () => void };
}

/** The share of the big title still showing below which the top bar's title takes over. */
export const TITLE_HANDOVER = 0.5;

/** Whether the big title has scrolled far enough out to fade it and show the collapsed one. */
export const bigTitleOut = (ratio: number): boolean => ratio < TITLE_HANDOVER;

/** Whether the top bar shows its small title: always, unless the page's big title is still in view. */
export const topBarTitleShown = (titleOut: boolean | undefined): boolean => titleOut !== false;

/** Whether the collapsed title sits in the middle of the top bar (a page with a big title of its own) or at the left. */
export const topBarTitleCentred = (titleOut: boolean | undefined): boolean =>
  titleOut !== undefined;

/** The top bar's hairline: only once content has scrolled under it (`scrollTop` of the page's scroller). */
export const barHairline = (scrollTop: number): boolean => scrollTop >= 1;

/** What the desktop top bar shows. Written by `PageHeader`, read by the shell's top bar. */
class PageHeaderState {
  current = $state.raw<PageHeaderEntry | null>(null);
  /** The build's Environment, set once by the shell; the phone title shows a SANDBOX badge from it. */
  env = $state<Environment | null>(null);

  /** Claim the bar; the returned function releases it unless a newer page already took over. */
  set(entry: PageHeaderEntry): () => void {
    this.current = entry;
    return () => {
      if (this.current === entry) this.current = null;
    };
  }
}

export const pageHeader = new PageHeaderState();
