<!--
  TabBar (phone): up to 4 tabs from core.phone_tabs, plus More for Settings and the rest. A Module can
  give its tab two extra gestures (`phoneTab`): tapping it while already there, and a long-press.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import Ellipsis from '~icons/lucide/ellipsis';
  import { navEntries, type PhoneTabActions } from '../lib/router';
  import { LongPress } from '../lib/long-press';
  import { claimGesture } from '../lib/pager-guard';
  import { readCore } from '../lib/settings/core';
  import { settingsQuery } from '../lib/settings/queries';
  import Sheet from '../lib/ui/Sheet.svelte';
  import ModuleBadge from './ModuleBadge.svelte';
  import { activeModuleId, isMoreActive, visibleTabs } from './phone-tabs';
  import { useEnabledModules } from './enabled.svelte';
  import { moduleContext } from './module-context';
  import { moduleMemory } from './module-memory.svelte';
  import { router } from './router';

  const settings = createQuery(() => settingsQuery);
  const enabled = useEnabledModules();
  const entries = $derived(navEntries(enabled.list));
  const ids = $derived(entries.map((e) => e.id));

  const tabIds = $derived(visibleTabs(readCore(settings.data?.values).phoneTabs, ids));
  const tabs = $derived(tabIds.flatMap((id) => entries.filter((e) => e.id === id)));
  const more = $derived(entries.filter((e) => !tabIds.includes(e.id)));
  const activeId = $derived(activeModuleId(router.pathname, entries));
  const moreActive = $derived(isMoreActive(activeId, tabIds));
  /** A tab or More item returns to where its Module was last; the active one goes to its root. */
  const target = (e: (typeof entries)[number]) =>
    router.href(e.id === activeId ? e.path : moduleMemory.resume(e));
  /** Only a Module's own tab has its tap and long-press actions. */
  const tabActions = (e: (typeof entries)[number]) => (e.primary ? e.manifest.phoneTab : undefined);
  let moreOpen = $state(false);

  // A long-press on a tab runs the Module's action; the tap that ends it must not also navigate.
  let held = false;
  let pressing: PhoneTabActions | undefined;
  let pressedEl: Element | null = null;
  const press = new LongPress({
    onpress: () => {
      held = true;
      claimGesture(pressedEl);
      pressing?.onLongPress?.(moduleContext);
    },
  });
  const touchLike = (e: PointerEvent) => e.pointerType !== 'mouse';

  function onTabClick(e: MouseEvent, tab: PhoneTabActions | undefined, active: boolean) {
    if (held) {
      held = false;
      e.preventDefault();
      return;
    }
    if (active && tab?.onActiveTap) {
      e.preventDefault();
      tab.onActiveTap(moduleContext);
    }
  }

  const item =
    'flex min-h-14 flex-1 cursor-pointer flex-col items-center justify-center gap-0.5 font-content text-2xs transition-colors duration-(--dur) ease-out active:scale-[0.96]';
</script>

<nav
  aria-label="Main"
  class="flex shrink-0 border-t border-line bg-side pb-[env(safe-area-inset-bottom)]"
>
  {#each tabs as e (e.id)}
    {@const active = activeId === e.id}
    <a
      href={target(e)}
      aria-current={active ? 'page' : undefined}
      class="{item} {active ? 'font-semibold text-ink' : 'text-muted'} [-webkit-touch-callout:none]"
      onclick={(ev) => onTabClick(ev, tabActions(e), active)}
      onpointerdown={(ev) => {
        held = false;
        if (!tabActions(e)?.onLongPress || !touchLike(ev)) return;
        pressing = tabActions(e);
        pressedEl = ev.currentTarget as Element;
        press.start(ev.clientX, ev.clientY);
      }}
      onpointermove={(ev) => press.move(ev.clientX, ev.clientY)}
      onpointerup={() => press.cancel()}
      onpointercancel={() => press.cancel()}
      oncontextmenu={(ev) => tabActions(e)?.onLongPress && ev.preventDefault()}
      draggable="false"
    >
      <span class="relative" style:color={active ? `var(${e.accentVar})` : 'inherit'}>
        <e.icon class="size-5" />
        {#if e.primary && e.manifest.useBadge && e.manifest.phoneBadge !== false}<ModuleBadge
            manifest={e.manifest}
            placement="corner"
          />{/if}
      </span>
      {e.name}
    </a>
  {/each}
  <button
    type="button"
    aria-current={moreActive ? 'page' : undefined}
    class="{item} {moreActive ? 'font-semibold text-ink' : 'text-muted'}"
    onclick={() => (moreOpen = true)}
  >
    <span style:color={moreActive ? 'var(--accent)' : 'inherit'}><Ellipsis class="size-5" /></span>
    More
  </button>
</nav>

<Sheet open={moreOpen} title="More" onclose={() => (moreOpen = false)}>
  <ul>
    {#each more as e (e.id)}
      <li>
        <a
          href={target(e)}
          onclick={() => (moreOpen = false)}
          class="flex h-12 items-center gap-3 rounded-sm px-3 font-content text-ink hover:bg-hover"
        >
          <span style:color="var({e.accentVar})"><e.icon class="size-5" /></span>
          {e.name}
        </a>
      </li>
    {/each}
  </ul>
</Sheet>
