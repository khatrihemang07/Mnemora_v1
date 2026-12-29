<!--
  AppShell: desktop = resizable sidebar + main; phone = main + bottom tab bar.
  Wires the app-wide effects (appearance, sidebar persistence, shortcuts) from small modules.
-->
<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { releaseChromeFocus } from '../lib/focus-after-render';
  import { createQuery } from '@tanstack/svelte-query';
  import PanelLeft from '~icons/lucide/panel-left';
  import Search from '~icons/lucide/search';
  import { type NavEntry, navEntries, PageView, RouterRoot } from '../lib/router';
  import { moduleContext } from './module-context';
  import {
    bareKeyFires,
    chordPrefix,
    overlayOpenIn,
    type PressedKey,
    rememberKey,
  } from '../lib/bare-key';
  import { isMac, isMobileOs, shortcutLabel } from '../lib/platform';
  import { appInfoQuery } from '../lib/settings/queries';
  import CommandPalette from '../lib/ui/CommandPalette.svelte';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import IconButton from '../lib/ui/IconButton.svelte';
  import Kbd from '../lib/ui/Kbd.svelte';
  import { pageHeader, topBarTitleCentred, topBarTitleShown } from '../lib/ui/page-header.svelte';
  import ResizablePanes from '../lib/ui/ResizablePanes.svelte';
  import Toaster from '../lib/ui/Toaster.svelte';
  import TooltipProvider from '../lib/ui/TooltipProvider.svelte';
  import { keyboard } from '../lib/keyboard.svelte';
  import { viewport } from '../lib/viewport.svelte';
  import { useAppearance } from './appearance.svelte';
  import {
    bareKeyFor,
    journalCommentsOf,
    moduleKeyFor,
    redirectForDisabled,
    topBarActions,
  } from './enabled-modules';
  import { provideJournalSource } from '../lib/router/journal-source';
  import { useEnabledModules } from './enabled.svelte';
  import ModuleOverlays from './ModuleOverlays.svelte';
  import ModuleSwitcher from './ModuleSwitcher.svelte';
  import { modules } from './registry';
  import PagePager from './PagePager.svelte';
  import { moduleMemory } from './module-memory.svelte';
  import { installContextMenuGuard } from './context-menu';
  import { router } from './router';
  import { sidebarWalk } from './sidebar-walk';
  import { activeModuleId } from './phone-tabs';
  import Sidebar from './Sidebar.svelte';
  import { paletteItemsFor, runShortcut } from './shell-commands';
  import { shell } from './shell-state.svelte';
  import { useSidebarPersistence } from './sidebar-persist.svelte';
  import { redoLatest, undoLatest } from '../lib/activity/session-undo.svelte';
  import { sessionKeyAction } from '../lib/activity/session-undo';
  import { resolveShortcut } from './shortcuts';
  import { MAX_WIDTH, RAIL_WIDTH, settleDrag, shownWidth } from './sidebar-layout';
  import TabBar from './TabBar.svelte';
  import TitleBar from './TitleBar.svelte';
  import TopBarTitle from './TopBarTitle.svelte';
  import { watchBarScroll } from './bar-scroll';

  const info = createQuery(() => appInfoQuery);
  $effect(() => {
    pageHeader.env = info.data?.environment ?? null;
  });
  useAppearance();
  onMount(installContextMenuGuard);
  useSidebarPersistence();
  const enabled = useEnabledModules();
  // The Journal's view of the Modules that are on: Todo's Comments vanish with Todo.
  provideJournalSource({
    get comments() {
      return journalCommentsOf(enabled.list);
    },
    navigate: moduleContext.navigate,
  });
  const paletteItems = $derived(paletteItemsFor(enabled.list));
  // Other Modules' top-bar buttons, for the pages that opt in (the Journal shows Todo's New task).
  const moduleActions = $derived(
    pageHeader.current?.moduleActions ? topBarActions(enabled.list, router.pathname) : [],
  );

  /** A page with a big title of its own shows its collapsed title in the middle of the top bar. */
  const centred = $derived(
    !!pageHeader.current && !pageHeader.current.heading && topBarTitleCentred(pageHeader.current.titleOut),
  );
  /** Content has scrolled under the top bar: only then does it draw its hairline. */
  let barScrolled = $state(false);
  let barWatch: ReturnType<typeof watchBarScroll> | undefined;
  const watchHairline = (host: HTMLElement) => {
    barWatch = watchBarScroll(host, (scrolled) => (barScrolled = scrolled));
    return () => {
      barWatch?.stop();
      barWatch = undefined;
    };
  };
  // A new page (or Todo view) starts at the top. Derived, so that a page only re-claiming the header
  // (its big title scrolling out) does not count as a new one.
  const barPage = $derived(`${router.pathname}|${pageHeader.current?.title ?? ''}`);
  $effect(() => {
    void barPage;
    untrack(() => barWatch?.reset());
  });

  const moduleId = $derived(activeModuleId(router.pathname, navEntries(enabled.list)));

  // Each Module's last place, for a swipe or a tap back to it (module-memory.svelte.ts).
  $effect(() => {
    const id = moduleId;
    const [pathname, search] = [router.pathname, router.search];
    untrack(() =>
      moduleMemory.record(id, pathname, search, navEntries(enabled.list).find((e) => e.id === id)?.resumeParams ?? []),
    );
  });
  // ⌥ + scroll or swipe opens the Module switcher (`ModuleSwitcher`): the Modules in the sidebar's
  // order, one step per stroke; letting go of ⌥ opens the highlighted one, taking its own last
  // place, as a tap on the sidebar does.
  const switcherEntries = $derived(sidebarWalk(navEntries(enabled.list)));
  async function openModule(to: NavEntry) {
    await router.navigate(moduleMemory.resume(to), { instant: true });
    void releaseChromeFocus();
  }
  const scrollStore = {
    get: (id: string, key: string) => moduleMemory.scrollFor(id, key),
    set: (id: string, key: string, top: number) => moduleMemory.saveScroll(id, key, top),
  };

  // A disabled Module's URL (bookmark, history, a switch-off elsewhere) falls back to Home.
  $effect(() => {
    if (!enabled.ready) return;
    const to = redirectForDisabled(router.pathname, modules, enabled.list);
    if (to) void router.navigate(to);
  });

  /** The bare key pressed last, for a chord's second key to look back at. */
  let previousKey: PressedKey | null = null;

  function onKeydown(e: KeyboardEvent) {
    const action = resolveShortcut(e, isMac);
    if (action) {
      e.preventDefault();
      runShortcut(action);
      return;
    }
    // ⌘Z / ⌘⇧Z undo and redo my own changes, outside text fields (inside, the editor's own).
    const sessionKey = sessionKeyAction(e, isMac, {
      target: e.target,
      overlayOpen: overlayOpenIn(document),
    });
    if (sessionKey) {
      e.preventDefault();
      void (sessionKey === 'undo' ? undoLatest() : redoLatest());
      return;
    }
    // Module keys (⌥H, ⌥J, ⌘, ...) work while typing, so they come before the typing check. They
    // are swallowed (no ∆ typed) but only run when no dialog or menu is open, as a sheet may hold
    // unsaved work.
    const moduleKey = moduleKeyFor(enabled.list, e, moduleContext, isMac);
    if (moduleKey) {
      e.preventDefault();
      if (!overlayOpenIn(document)) {
        moduleKey.run(moduleContext);
        void releaseChromeFocus();
      }
      return;
    }
    // A bare letter (Q) is a shortcut only when nothing is being typed into and nothing is open.
    // A chord is a bare key that counts right after another one (none is claimed now).
    const scene = { target: e.target, overlayOpen: overlayOpenIn(document) };
    const now = Date.now();
    const prior = chordPrefix(previousKey, now);
    previousKey = rememberKey(e, scene, now);
    const bare = bareKeyFor(enabled.list, e.key, moduleContext, prior);
    if (bare && bareKeyFires(e, bare.key, scene)) {
      e.preventDefault();
      // A chord is used up by its second key.
      if (bare.after !== undefined) previousKey = null;
      bare.run(moduleContext);
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<TooltipProvider>
  <RouterRoot />
  <div
    class="flex h-full flex-col bg-bg text-ink {viewport.isPhone ? 'pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]' : ''}"
    style:padding-bottom={viewport.isPhone && keyboard.open ? `${keyboard.inset}px` : undefined}
  >
    {#if viewport.isPhone}
      <PagePager scroll={scrollStore}>
        {#snippet bar()}
          {#if !keyboard.open}<div data-pager-bar class="shrink-0"><TabBar /></div>{/if}
        {/snippet}
      </PagePager>
    {:else if shell.layoutReady}
      <ResizablePanes
        width={shownWidth(shell.layout)}
        minWidth={RAIL_WIDTH}
        maxWidth={MAX_WIDTH}
        rail={shell.layout.rail}
        onResize={(px) => (shell.layout = settleDrag(px, shell.layout))}
        onReset={() => shell.resetSidebar()}
      >
        {#snippet sidebar()}
          <Sidebar />
        {/snippet}
        {#snippet main()}
          {#snippet centreTitle()}
            {#if pageHeader.current}<TopBarTitle entry={pageHeader.current} variant="centre" />{/if}
          {/snippet}
          <!-- @container: the top-bar buttons collapse to icons when this column is narrow. -->
          <div
            class="@container flex h-full min-w-0 flex-col"
            data-title-collapsed={centred && topBarTitleShown(pageHeader.current?.titleOut) ? '' : undefined}
          >
            <TitleBar controls bar hairline={barScrolled} center={centred ? centreTitle : undefined}>
              <!-- Expanded, the collapse button lives in the sidebar's top right; only the rail asks for it back here. -->
              <div class="pl-2 {isMac && shell.layout.rail ? 'pl-4' : ''}">
                {#if shell.layout.rail}
                  <IconButton
                    icon={PanelLeft}
                    label="Toggle sidebar"
                    shortcut={shortcutLabel('\\')}
                    onclick={() => shell.toggleSidebar()}
                  />
                {/if}
              </div>
              {#if pageHeader.current?.back}
                <IconButton
                  icon={ArrowLeft}
                  label={pageHeader.current.back.label}
                  class="ml-1"
                  onclick={pageHeader.current.back.onclick}
                />
              {/if}
              {#if pageHeader.current?.heading}
                <div class="ml-2 flex min-w-0 items-center gap-2">{@render pageHeader.current?.heading?.()}</div>
              {:else if pageHeader.current && !centred}
                <TopBarTitle entry={pageHeader.current} variant="left" />
              {/if}
              {#snippet trailing()}
                <div class="flex items-center gap-2 pr-3">
                  {#each moduleActions as action (action.id)}
                    {#await action.load() then loaded}<loaded.default ctx={moduleContext} />{/await}
                  {/each}
                  {@render pageHeader.current?.actions?.()}
                  <button
                    type="button"
                    onclick={() => (shell.paletteOpen = true)}
                    aria-label="Search"
                    class="flex h-7 cursor-pointer items-center gap-2 rounded-sm border border-line bg-surface px-2.5 text-sm text-faint
                      transition-[transform,background-color] duration-(--dur) ease-out hover:bg-hover active:scale-[0.96]"
                  >
                    <Search class="bar-label size-3.5" />
                    <span class="bar-label">Search…</span>
                    <Kbd keys={shortcutLabel('K')} />
                  </button>
                </div>
              {/snippet}
            </TitleBar>
            <main class="min-h-0 flex-1" {@attach watchHairline}>
              <div class="h-full">
                {#key router.pathname}
                  <div class="h-full route-fade">
                    <PageView {moduleId} pathname={router.pathname} search={router.search} active scroll={scrollStore} />
                  </div>
                {/key}
              </div>
            </main>
          </div>
        {/snippet}
      </ResizablePanes>
    {/if}
  </div>
  <CommandPalette open={shell.paletteOpen} items={paletteItems} onclose={() => (shell.paletteOpen = false)} />
  <ModuleOverlays enabled={enabled.list} />
  {#if !viewport.isPhone && !isMobileOs}
    <ModuleSwitcher entries={switcherEntries} currentId={moduleId} onopen={(to) => void openModule(to)} />
  {/if}
  <Toaster />
</TooltipProvider>
