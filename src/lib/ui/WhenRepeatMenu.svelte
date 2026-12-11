<!--
  WhenRepeatMenu: the phone Date sheet's Repeat popover, hung above the Repeat row. Presets worded
  from the picked day (Every day, Every week on Fri, Every weekday (Mon–Fri), Every month on the
  11th, Every year on Dec 11), "Custom…" (the caller opens the full Repeat panel) and, with a Repeat
  set, Clear. The current preset is ticked.
-->
<script lang="ts">
  import Check from '~icons/lucide/check';
  import Popover from './Popover.svelte';
  import { phoneRepeatPresets, presetKey, type RepeatRule } from './when-repeat';

  interface Props {
    open: boolean;
    anchor: HTMLElement | null;
    date: string;
    rule: RepeatRule | null;
    onpick: (rule: RepeatRule | null) => void;
    oncustom: () => void;
  }
  let { open = $bindable(), anchor, date, rule, onpick, oncustom }: Props = $props();

  const presets = $derived(phoneRepeatPresets(date));
  const current = $derived(presetKey(rule));
  const custom = $derived(rule !== null && (current === null || rule.mode === 'after'));

  function pick(next: RepeatRule | null) {
    open = false;
    onpick(next);
  }

  const row =
    'flex min-h-12 w-full cursor-pointer items-center justify-between gap-3 px-6 text-left text-md text-ink active:bg-active';
</script>

<Popover bind:open {anchor} label="Repeat" side="top" align="end" bare>
  <div class="w-[min(21rem,calc(100vw-4rem))] py-2" role="menu">
    {#each presets as p (p.key)}
      <button type="button" role="menuitem" onclick={() => pick(p.rule)} class={row}>
        <span>{p.label}</span>
        {#if !custom && current === p.key}<Check class="size-4 text-hue-todo" />{/if}
      </button>
    {/each}
    <button
      type="button"
      role="menuitem"
      onclick={() => {
        open = false;
        oncustom();
      }}
      class={row}
    >
      <span>Custom…</span>
      {#if custom}<Check class="size-4 text-hue-todo" />{/if}
    </button>
    {#if rule}
      <hr class="mx-3 my-1 border-line" />
      <button type="button" role="menuitem" onclick={() => pick(null)} class="{row} font-semibold text-hue-todo">Clear</button>
    {/if}
  </div>
</Popover>
