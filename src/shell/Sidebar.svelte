<!--
  Sidebar: the collapse button at the top right (the rail has none: its reopen button is in the page's top bar), Search entry, Modules, then Sync and Settings in the bottom group, plus Environment and
  version. It fits the minimum window height at the normal Text size; a column that does overflow
  (a large Text size) scrolls natively. The wheel does nothing here but scroll.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import PanelLeft from '~icons/lucide/panel-left';
  import Search from '~icons/lucide/search';
  import { navEntries } from '../lib/router';
  import { activeModuleId } from './phone-tabs';
  import { isMac, shortcutLabel } from '../lib/platform';
  import { appInfoQuery } from '../lib/settings/queries';
  import AppMark from '../lib/ui/AppMark.svelte';
  import EnvBadge from '../lib/ui/EnvBadge.svelte';
  import IconButton from '../lib/ui/IconButton.svelte';
  import NavItem from './NavItem.svelte';
  import TitleBar from './TitleBar.svelte';
  import { moduleKeyLabelFor } from './enabled-modules';
  import { useEnabledModules } from './enabled.svelte';
  import { router } from './router';
  import { shell } from './shell-state.svelte';

  const info = createQuery(() => appInfoQuery);
  const enabled = useEnabledModules();
  const entries = $derived(navEntries(enabled.list));
  const main = $derived(entries.filter((e) => e.manifest.nav.placement !== 'bottom'));
  const bottom = $derived(entries.filter((e) => e.manifest.nav.placement === 'bottom'));
  const rail = $derived(shell.layout.rail);
  // By entry, so Reflections and AI (one Module, two entries) never light together.
  const activeId = $derived(activeModuleId(router.pathname, entries));
</script>

<nav aria-label="Main" class="flex h-full flex-col bg-side">
  <TitleBar>
    {#snippet trailing()}
      {#if !rail}
        <div class="pr-2">
          <IconButton
            icon={PanelLeft}
            label="Toggle sidebar"
            shortcut={shortcutLabel('\\')}
            onclick={() => shell.toggleSidebar()}
          />
        </div>
      {/if}
    {/snippet}
  </TitleBar>
  <div class="flex items-center gap-2.5 px-4 pb-3 {rail ? 'justify-center px-0' : ''}">
    <AppMark />
    {#if !rail}
      <span class="font-display text-base" style="font-weight: var(--display-weight)">Mnemora</span>
    {/if}
  </div>
  <div class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto px-2 pb-2">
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
        label={e.name}
        icon={e.icon}
        href={router.href(e.path)}
        active={activeId === e.id}
        accentVar={e.accentVar}
        badgeOf={e.primary ? e.manifest : undefined}
        keyHint={moduleKeyLabelFor(enabled.list, e.id, isMac)}
        {rail}
      />
    {/each}
    <div class="flex-1"></div>
    {#each bottom as e (e.id)}
      <NavItem
        label={e.name}
        icon={e.icon}
        href={router.href(e.path)}
        active={activeId === e.id}
        accentVar={e.accentVar}
        badgeOf={e.primary ? e.manifest : undefined}
        keyHint={moduleKeyLabelFor(enabled.list, e.id, isMac)}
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
