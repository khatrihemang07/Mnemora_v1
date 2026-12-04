<!--
  WelcomeCard: the first thing after turning Sync on, shown on Devices until the first pairing.
  Three lines on how it works, this device's name (prefilled from the computer or phone) and the two
  ways to start pairing; the sheet itself is PairSheet, mounted by the Devices page.
-->
<script lang="ts">
  import type { Component } from 'svelte';
  import GitMerge from '~icons/lucide/git-merge';
  import Plus from '~icons/lucide/plus';
  import Radar from '~icons/lucide/radar';
  import ShieldCheck from '~icons/lucide/shield-check';
  import Wifi from '~icons/lucide/wifi';
  import Button from '../../lib/ui/Button.svelte';
  import Card from '../../lib/ui/Card.svelte';
  import DeviceNameField from './DeviceNameField.svelte';
  import { WELCOME_LINE, welcomeLine } from './local-network';
  import { pairing } from './pairing.svelte';
  import { isMac } from '../../lib/platform';
  import { createQuery } from '@tanstack/svelte-query';
  import LocalNetworkBanner from './LocalNetworkBanner.svelte';
  import MobileDataBanner from './MobileDataBanner.svelte';
  import { devicesQuery, watchDevices, whileMounted } from './queries';

  // D13: a blocked Local Network shows here too, before anything is paired.
  const devices = createQuery(() => devicesQuery);

  // The banner and the "Mnemora will ask" line follow Local Network changes live.
  $effect(() => whileMounted(watchDevices));

  const lines: { icon: Component<{ class?: string }>; text: string }[] = [
    { icon: Wifi, text: 'Your devices talk directly, on the same Wi-Fi or over Tailscale.' },
    {
      icon: ShieldCheck,
      text: 'Nothing is stored anywhere else. Only devices you pair can connect.',
    },
    {
      icon: GitMerge,
      text: 'Changes merge on their own. If the same text was rewritten on two devices, Sync keeps both and asks you.',
    },
    // macOS 15+ asks before Mnemora may find devices on the network; tell them first (D12).
    ...(welcomeLine(isMac, devices.data?.this_device) ? [{ icon: Radar, text: WELCOME_LINE }] : []),
  ];
</script>

<Card>
  <LocalNetworkBanner device={devices.data?.this_device} class="mb-3" />
  <MobileDataBanner device={devices.data?.this_device} focusNext="[data-pair-device]" class="mb-3" />
  <h2 class="font-content text-xl" style="font-weight: var(--display-weight); letter-spacing: var(--display-track)">
    Keep your devices in step
  </h2>
  <ul class="mt-2.5 flex flex-col">
    {#each lines as l (l.text)}
      <li class="flex items-start gap-2.5 border-line py-2 not-first:border-t">
        <l.icon class="mt-0.5 size-4 shrink-0 text-faint" />
        <span class="font-content">{l.text}</span>
      </li>
    {/each}
  </ul>
  <div class="mt-4 font-content text-sm text-muted">This device’s name</div>
  <DeviceNameField class="mt-1" />
  <div class="mt-4 flex flex-wrap items-center gap-2">
    <Button variant="primary" data-pair-device onclick={() => void pairing.start('show')}><Plus class="size-4" /> Pair a device</Button>
    <Button variant="ghost" onclick={() => void pairing.start('enter')}>Enter a code from another device</Button>
  </div>
</Card>
