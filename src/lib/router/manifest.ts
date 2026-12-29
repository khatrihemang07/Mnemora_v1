import type { Component } from 'svelte';
import type { CommentWithFiles, ItemRef, StagedFile } from '../ipc/bindings';

export type RoutePath = `/${string}`;
export type RouteLoader = () => Promise<{ default: Component }>;

/** What a Home card receives: the shell's context, so its buttons can navigate. */
export interface HomeCardProps {
  ctx: ModuleContext;
}
export type HomeCardLoader = () => Promise<{ default: Component<HomeCardProps> }>;

/** What the shell gives a Module's overlay: the context, so a sheet can navigate (Open in a toast). */
export interface OverlayProps {
  ctx: ModuleContext;
}

/** What the shell gives a Module's top-bar button: `ctx.isActive` says whether its own page is showing. */
export interface TopBarActionProps {
  ctx: ModuleContext;
}
export type TopBarActionLoader = () => Promise<{ default: Component<TopBarActionProps> }>;

/**
 * A count beside a Module's name in the sidebar and the phone tab bar; red when `alert`. `tone`
 * recolours it (Sync's hue, or amber for a warning), `text` replaces the number (Sync's "!" while
 * paused), and `label` is what a screen reader says (default: the count as "due or overdue").
 */
export interface ModuleBadge {
  count: number;
  alert: boolean;
  tone?: 'sync' | 'warn';
  text?: string;
  label?: string;
}

/** What the shell hands to a Module's actions, so Modules never import the shell. */
export interface ModuleContext {
  navigate: (path: RoutePath) => void;
  /** Whether the app is on that path (a sidebar tree shows its active row only inside its Module). */
  isActive: (path: RoutePath) => boolean;
}

/**
 * A Module key (ADR 0011, amendment 2026-12-20): ⌥+letter (Alt off a Mac), or ⌘, for Settings. It
 * works everywhere, typing included, but not while a dialog or menu is open. The first enabled
 * Module (by nav order) that claims a key and whose `when` holds gets it.
 */
export interface ModuleKey {
  /** A single letter, or `,`. Matched on the physical key. */
  key: string;
  /** `alt` (default), or `primary` (Cmd on a Mac, Ctrl elsewhere). */
  mod?: 'alt' | 'primary';
  /** The nav entry this key goes to (its id), so the palette shows the key beside "Go to ...". */
  navId?: string;
  /** What a jump key goes to, for Settings ▸ Shortcuts' "Go to ..." row ("Todo Inbox"). Absent: no row there. */
  goto?: string;
  when?: (ctx: ModuleContext) => boolean;
  run: (ctx: ModuleContext) => void;
}

/**
 * A bare single-key shortcut a Module owns across the whole app (ADR 0011): Q for Todo's quick
 * add. It fires only when nothing is being typed into and no dialog or menu is open, with no
 * modifier held. The first enabled Module (by nav order) that claims a key gets it.
 */
export interface BareKey {
  /** A single letter, either case, or `/` or `?`. */
  key: string;
  /**
   * Makes it a two-key chord: this key counts only right after `after` (a single letter), pressed no
   * more than `CHORD_MS` before: `{ key: 'y', after: 'g' }` is "G then Y" (Activity). A key with
   * `after` never fires on its own, and the first key keeps whatever it does by itself.
   */
  after?: string;
  /** Only when this holds: a key a Module also uses for something else in its own view yields. */
  when?: (ctx: ModuleContext) => boolean;
  run: (ctx: ModuleContext) => void;
}

/**
 * What a Module does with its own tab in the phone tab bar, beyond going to its page: when the tab
 * is tapped while the Module is already on screen, and when it is long-pressed (from any page).
 */
export interface PhoneTabActions {
  onActiveTap?: (ctx: ModuleContext) => void;
  onLongPress?: (ctx: ModuleContext) => void;
}

/** A command a Module adds to the ⌘K palette. */
export interface ModuleAction {
  id: string;
  label: string;
  icon?: Component<{ class?: string }>;
  shortcut?: string;
  /**
   * Makes it a query action: it appears once something is typed in the palette, labelled with
   * that text ("Search Journal for 'river'"), and `run` receives it.
   */
  queryLabel?: (query: string) => string;
  /**
   * For a query action: a short line saying what `run` would do with the text (Todo's "Add task"
   * shows how it read the date, Priority and List). Asked as the text changes; none shows nothing.
   */
  queryPreview?: (query: string) => Promise<string | null>;
  /** A short note on the right of the row, asked while the palette renders ("2 waiting"). */
  hint?: () => string | null;
  run: (ctx: ModuleContext, query: string) => void;
}

/**
 * A Module's on/off switch when it is a Device setting rather than a Preference (Sync): read from
 * the device file and never synced, so each device chooses for itself. Created during component
 * setup, like `useBadge`, so it may hold queries.
 */
export interface DeviceSwitch {
  /** Whether the Module is on for this device. */
  readonly on: boolean;
  /** The device file has been read, so `on` can be trusted (until then it reads off). */
  readonly ready: boolean;
  /** Asks for it on or off. Turning off may ask first; turning on may open the Module. */
  set: (on: boolean) => void;
}

/**
 * A second stop a Module puts in the nav (sidebar, More, the phone swipe walk, the tab bar chooser):
 * its own page of the Module with its own name, icon, place in the order and remembered place
 * (AI's Reflections). Its `path` must be one of the Module's routes. It is on and off with the
 * Module, and carries no badge or phone-tab actions.
 */
export interface ExtraNavEntry {
  /** Unique across all nav entries; also the id stored in the phone tab list. */
  id: string;
  label: string;
  icon: Component<{ class?: string }>;
  path: RoutePath;
  /** Same scale as `nav.order`. */
  order: number;
  /** Like the Module's `resumeParams`, for this entry's own pages. */
  resumeParams?: string[];
}

/** A Task the Journal's picker can offer for a Comment. */
export interface CommentTaskRef {
  id: string;
  title: string;
  /** Due date, `YYYY-MM-DD`, or null. */
  due: string | null;
}

/** How the Task of a kept Comment stands: open or done both take it; gone means it was deleted. */
export interface CommentTaskStanding {
  state: 'open' | 'done' | 'gone';
  title: string;
}

/**
 * A Module's Comments as the Journal shows them on the days they were written, and what the Journal's
 * writing box needs to post one (ADR 0002: the Journal never imports the Module; the shell hands its
 * contribution over while the Module is on).
 */
export interface JournalCommentsContribution {
  /** The query key of the Comments written on the local days `first`..`last`, under the Module's own key. */
  key: (first: string, last: string) => readonly unknown[];
  /** Loads them, oldest first, for the device's time zone. */
  load: (first: string, last: string, timeZone: string) => Promise<CommentWithFiles[]>;
  /** The route that opens a Comment's Task, where it can be edited or deleted. */
  openTask: (taskId: string) => RoutePath;
  /** The open Tasks a Comment can go on, in the Module's order. Rejects when they cannot be read. */
  openTasks: () => Promise<CommentTaskRef[]>;
  /** The picker's rows for the typed text: the matching Tasks, due ones first (the Module's rules). */
  pickerRows: (tasks: CommentTaskRef[], query: string, today: string) => CommentTaskRef[];
  /** Adds the Comment (text and files) to the Task; the reason it could not be saved, or null when it was. */
  post: (taskId: string, body: string, files: StagedFile[]) => Promise<string | null>;
  /** How the Task of a kept Comment stands now. */
  standing: (taskId: string) => Promise<CommentTaskStanding>;
}

/** What a Module tells the shell about itself. Registered in one place: `shell/registry.ts`. */
export interface ModuleManifest {
  id: string;
  name: string;
  /** One line under the name in Settings ▸ Modules, for a Module that needs explaining. */
  description?: string;
  icon: Component<{ class?: string }>;
  /** CSS custom property holding this Module's hue, e.g. `--hue-home`. */
  accentVar: string;
  routes: { path: RoutePath; component: RouteLoader }[];
  /**
   * Query parameters worth coming back to: when the phone returns to this Module (a swipe or a tap)
   * it restores them with the last path (AI's `conversation`). Any other parameter, a sheet's
   * included, is dropped.
   */
  resumeParams?: string[];
  nav: { order: number; placement?: 'main' | 'bottom' };
  /** More nav entries of this Module, each its own stop (see `ExtraNavEntry`). */
  extraNav?: ExtraNavEntry[];
  /** Home and Settings: always on, no switch in Settings ▸ Modules. */
  required?: true;
  /**
   * `false`: off until the user opts in (Sync). Enabled = (default on and not disabled) or
   * (default off and opted in); see `enabledModules`. Absent means on by default.
   */
  defaultEnabled?: false;
  /** For a default-off Module whose on/off is a Device setting: the shell reads and sets it here. */
  deviceSwitch?: (ctx: ModuleContext) => DeviceSwitch;
  /**
   * The Module's badge. Called while a sidebar row or tab renders (it may create queries), and
   * read reactively; none means nothing to show.
   */
  useBadge?: () => { readonly badge: ModuleBadge | null };
  /** `false`: the badge shows in the desktop sidebar only, never on the phone tab bar (Sync). */
  phoneBadge?: false;
  /**
   * A button this Module offers in other Modules' top bars, on desktop pages that opt in
   * (`PageHeader`'s `moduleActions`: every page whose top bar shows them). Shown while the Module is
   * on, in nav order and before the page's own actions. Left out of the Module's own pages unless
   * `topBarActionOnOwnPage` is set.
   */
  topBarAction?: TopBarActionLoader;
  /** Also show `topBarAction` on this Module's own pages (default false). */
  topBarActionOnOwnPage?: boolean;
  /** A card on Home, loaded only when Home renders it. */
  homeCard?: HomeCardLoader;
  /** The card goes right after the greeting, before the other Modules' cards (AI's Next). */
  homeCardFirst?: true;
  /** The Module's own Settings section, appended after the core sections. */
  settingsSection?: { label: string; icon: Component<{ class?: string }>; component: RouteLoader };
  paletteActions?: ModuleAction[];
  /** What its phone tab does when tapped again or long-pressed (Todo: back to Today, Quick add). */
  phoneTab?: PhoneTabActions;
  /** Bare single-key shortcuts that work anywhere in the app. */
  bareKeys?: BareKey[];
  /** Module keys: ⌥+letter jumps and creates, which also work while typing. */
  moduleKeys?: ModuleKey[];
  /** A component the shell mounts for as long as the Module is on (a floating box a key opens). */
  overlay?: () => Promise<{ default: Component<OverlayProps> | Component }>;
  /**
   * A link that opens the app on this Module (`mnemora://‹id›?...`, from the Todo widget). It sets
   * whatever the link names and returns the path to go to, with a query if the page takes one.
   * Without it the link goes Home.
   */
  openLink?: (url: URL) => RoutePath;
  /**
   * The glyph of each kind of Activity row this Module writes (`done`, `moved`...), by the kind's
   * name. Activity draws a kind with its own Module's glyph, then any other Module's that names it
   * (Sync's Conflict kinds sit on every Module's rows), then a generic one.
   */
  activityKinds?: Record<string, Component<{ class?: string }>>;
  /**
   * How a deleted item of this Module comes back, from its History panel in Activity: the entities
   * it can restore and the Module's own restore command for one.
   */
  activityRestore?: { entities: string[]; run: (item: ItemRef) => Promise<void> };
  /** What the Journal shows of this Module on its days (its Comments). Given to the Journal only while the Module is on. */
  journalComments?: JournalCommentsContribution;
}
