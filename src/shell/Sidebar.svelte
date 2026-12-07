<!--
  Sidebar: Search entry, Modules, then Sync and Settings in the bottom group, plus Environment and
  version. It fits the minimum window height at the normal Text size, so its column does not scroll
  and the wheel over it changes Module: a horizontal swipe always, a vertical scroll while the column
  has nothing to scroll (down is next), in the order shown here. A column that does overflow (a
  large Text size) scrolls natively.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import Search from '~icons/lucide/search';
  import { navEntries } from '../lib/router';
  import { shortcutLabel } from '../lib/platform';
  import { appInfoQuery } from '../lib/settings/queries';
  import AppMark from '../lib/ui/AppMark.svelte';
  import EnvBadge from '../lib/ui/EnvBadge.svelte';
  import NavItem from './NavItem.svelte';
  import TitleBar from './TitleBar.svelte';
  import { useEnabledModules } from './enabled.svelte';
  import { router } from './router';
  import { activeModuleId, swipedModule } from './phone-tabs';
  import { shell } from './shell-state.svelte';
  import { wheelNav } from '../lib/wheel-nav';

  const info = createQuery(() => appInfoQuery);
  const enabled = useEnabledModules();
  const entries = $derived(navEntries(enabled.list));
  const main = $derived(entries.filter((e) => e.manifest.nav.placement !== 'bottom'));
  const bottom = $derived(entries.filter((e) => e.manifest.nav.placement === 'bottom'));
  const rail = $derived(shell.layout.rail);

  /** The wheel: one Module along the sidebar's own order, stopping at both ends. */
  function stepModule(step: -1 | 1) {
    const walk = [...main, ...bottom].map((e) => e.id);
    const id = swipedModule(walk, activeModuleId(router.pathname, entries), step);
    const to = entries.find((e) => e.id === id);
    if (to) void router.navigate(to.path, { slide: step === 1 ? 'next' : 'prev' });
  }
</script>

<nav aria-label="Main" class="flex h-full flex-col bg-side" use:wheelNav={{ area: 'sidebar', onstep: stepModule }}>
  <TitleBar />
  <div class="flex items-center gap-2.5 px-4 pb-3 {rail ? 'justify-center px-0' : ''}">
    <AppMark />
    {#if !rail}
      <span class="font-display text-base" style="font-weight: var(--display-weight)">Mnemora</span>
    {/if}
  </div>
  <div data-wheel-column class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto px-2 pb-2">
    <NavItem
      label="Search"
      icon={Search}
      {rail}
      shortcut={shortcutLabel('K')}
      onclick={() => (shell.paletteOpen = true)}
    />
    {#if !rail}
      <div class="px-2.5 pt-3 pb-1 text-xs font-medium text-faint">Modules</div>
    {:else}
      <div class="my-1.5 h-px bg-line"></div>
    {/if}
    {#each main as e (e.id)}
      <NavItem
        label={e.manifest.name}
        icon={e.manifest.icon}
        href={router.href(e.path)}
        active={router.isActive(e.path)}
        accentVar={e.manifest.accentVar}
        badgeOf={e.manifest}
        {rail}
      />
    {/each}
    <div class="flex-1"></div>
    {#each bottom as e (e.id)}
      <NavItem
        label={e.manifest.name}
        icon={e.manifest.icon}
        href={router.href(e.path)}
        active={router.isWithin(e.path)}
        accentVar={e.manifest.accentVar}
        badgeOf={e.manifest}
        {rail}
      />
    {/each}
  </div>
  <div class="flex items-center gap-2 px-3.5 py-2.5 text-xs text-faint {rail ? 'justify-center px-0' : ''}">
    {#if info.data}
      <EnvBadge env={info.data.environment} compact={rail} />
      {#if !rail}<span>v{info.data.version}</span>{/if}
    {/if}
  </div>
</nav>
