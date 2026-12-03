<!-- MobileDataBanner: the phone is on mobile data and "Allow over mobile data" is off, so Sync waits. On Devices, the Welcome card and the Pair sheet, with the one button that turns the setting on (the same as Settings › Sync). Nothing is drawn while Sync is not paused on mobile data. -->
<script lang="ts">
  import { tick } from 'svelte';
  import Pause from '~icons/lucide/pause';
  import type { ThisDevice } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import { notifyError } from '../../lib/ui/toast';
  import { allowMobileData, mobileDataBanner } from './mobile-data';
  import { refreshSync } from './queries';

  let {
    device,
    onallowed,
    focusNext,
    class: className = '',
  }: {
    device: Pick<ThisDevice, 'paused_on_mobile_data'> | undefined;
    /** Called once the setting is on, for a view that has to start again (the Pair sheet). */
    onallowed?: () => void | Promise<void>;
    /** A selector for the control to focus once the banner is gone (its button unmounts with it). */
    focusNext?: string;
    class?: string;
  } = $props();

  const banner = $derived(mobileDataBanner(device));
  let busy = $state(false);

  async function allow() {
    busy = true;
    try {
      await allowMobileData();
      await refreshSync();
      await onallowed?.();
      await tick();
      if (focusNext) document.querySelector<HTMLElement>(focusNext)?.focus();
    } catch (e) {
      notifyError(e instanceof Error ? e.message : 'Could not save');
    } finally {
      busy = false;
    }
  }
</script>

{#if banner}
  <div
    role="alert"
    data-mobile-data-paused
    class="flex flex-wrap items-start gap-2.5 rounded-md border border-[color-mix(in_oklch,var(--warning)_50%,transparent)] bg-[color-mix(in_oklch,var(--warning)_16%,transparent)] px-3.5 py-2.5 text-left text-sm text-ink {className}"
  >
    <Pause class="mt-0.5 size-4 shrink-0 text-warning-ink" />
    <div class="min-w-0 flex-1">
      <b class="font-semibold">{banner.title}</b><br />
      <span class="text-muted">{banner.body}</span>
    </div>
    <Button size="sm" disabled={busy} onclick={allow}>{banner.button}</Button>
  </div>
{/if}
