<!--
  ReflectionsSettings: the Reflections Card in AI Settings, beside Providers. The switch, the
  Provider and Model that make them (they follow the ones used last until one is chosen here) and a
  status line. Changes save at once: this is a Device setting. The Day end (01:00) is fixed and not shown.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { urlParam } from '../../lib/router/url-param';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { commands, type ReflectionSettingsChange } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { unwrap } from '../../lib/ipc/unwrap';
  import Button from '../../lib/ui/Button.svelte';
  import Chip from '../../lib/ui/Chip.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import SettingRow from '../../lib/ui/SettingRow.svelte';
  import SettingSection from '../../lib/ui/SettingSection.svelte';
  import Switch from '../../lib/ui/Switch.svelte';
  import { notifyError } from '../../lib/ui/toast';
  import type { Choice } from './choice';
  import ModelPicker from './ModelPicker.svelte';
  import { refreshReflections } from './reflections-events';
  import { aiKeys, reflectionSettingsOptions, reflectionStatusOptions } from './queries';
  import { settingsStatus } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';

  const local = useLocalContext();
  const settings = createQuery(() => reflectionSettingsOptions);
  const status = createQuery(() => reflectionStatusOptions);

  let pickerOpen = $state(false);
  let pill = $state<HTMLButtonElement | null>(null);

  const current = $derived(settings.data ?? null);
  const choice = $derived<Choice | null>(
    current?.provider_id && current.model ? { providerId: current.provider_id, model: current.model } : null,
  );
  let card = $state<HTMLElement | null>(null);
  let lit = $state(false);

  // Arriving from `/settings?focus=reflections`: scroll here, light the card for a moment and focus
  // the switch. Read once, once the card has rendered.
  $effect(() => {
    if (urlParam.get('focus') !== 'reflections' || !card || !current) return;
    urlParam.delete('focus', true);
    centreInScroller(card);
    card.querySelector<HTMLElement>('[role="switch"]')?.focus({ preventScroll: true });
    lit = true;
    setTimeout(() => (lit = false), 1800);
  });

  // Centre the card in its own scrolling container only: `scrollIntoView` also scrolls the shell's
  // `overflow: hidden` wrappers, which shifted the whole window up on desktop.
  function centreInScroller(element: HTMLElement) {
    let scroller = element.parentElement;
    while (scroller) {
      const overflow = getComputedStyle(scroller).overflowY;
      if ((overflow === 'auto' || overflow === 'scroll') && scroller.scrollHeight > scroller.clientHeight) break;
      scroller = scroller.parentElement;
    }
    if (!scroller) return;
    const box = element.getBoundingClientRect();
    const frame = scroller.getBoundingClientRect();
    const top = scroller.scrollTop + box.top - frame.top - (scroller.clientHeight - box.height) / 2;
    scroller.scrollTo({ top: Math.max(0, top), behavior: prefersReducedMotion() ? 'auto' : 'smooth' });
  }

  const line = $derived(status.data ? settingsStatus(status.data, new Date(), local.timeFormat) : '');

  async function change(next: Partial<ReflectionSettingsChange>) {
    if (!current) return;
    const request: ReflectionSettingsChange = {
      enabled: current.enabled,
      provider_id: current.follows_last_used ? null : current.provider_id,
      model: current.follows_last_used ? null : current.model,
      ...next,
    };
    try {
      const saved = await unwrap(commands.aiReflectionsSettingsSet(request));
      queryClient.setQueryData(aiKeys.reflectionSettings, saved);
      void refreshReflections(queryClient);
    } catch (failure) {
      notifyError(failure instanceof Error ? failure.message : 'Could not save the Reflections settings.');
    }
  }
</script>

<div
  bind:this={card}
  class="-mx-2 rounded-2xl px-2 pt-2 transition-colors duration-(--dur-fade) {lit ? 'bg-accent-soft' : ''}"
>
<SettingSection
  title="Reflections"
  description="A short account of each finished Day, Week and Month, and what comes next. Made on this device, with the Provider you choose."
>
  {#if settings.isError}
    <div class="p-(--pad)"><ErrorBanner error={settings.error} onretry={() => void settings.refetch()} /></div>
  {:else if current}
    <SettingRow label="Make Reflections" hint="Yesterday’s Next shows on Home each morning.">
      <Switch
        checked={current.enabled}
        label="Make Reflections"
        onchange={(enabled) => void change({ enabled })}
      />
    </SettingRow>
    <SettingRow
      label="Provider and Model"
      hint={current.follows_last_used ? 'Follows the ones you asked with last.' : 'Chosen here.'}
    >
      <div class="flex flex-wrap items-center gap-2">
        <Chip bind:ref={pill} onclick={() => (pickerOpen = true)} aria-label="Provider and Model">
          <span class="max-w-56 truncate">
            {current.provider_name && current.model
              ? `${current.model} · ${current.provider_name}`
              : 'Choose a Model'}
          </span>
        </Chip>
        {#if !current.follows_last_used}
          <Button variant="ghost" onclick={() => void change({ provider_id: null, model: null })}>
            Use the last one I asked with
          </Button>
        {/if}
      </div>
    </SettingRow>
    <p class="p-(--pad) font-content text-sm text-muted" aria-live="polite">{line}</p>
  {/if}
</SettingSection>
</div>

<ModelPicker
  bind:open={pickerOpen}
  anchor={pill}
  {choice}
  onpick={(picked) => void change({ provider_id: picked.providerId, model: picked.model })}
/>
