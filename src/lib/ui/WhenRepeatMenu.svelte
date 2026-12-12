<!--
  WhenRepeatMenu: the phone Date sheet's Repeat menu (a PhoneMenu), hung above the Repeat row. Presets worded
  from the picked day (Every day, Every week on Fri, Every weekday (Mon–Fri), Every month on the
  11th, Every year on Dec 11), "Custom…" (the caller opens the full Repeat panel) and, with a Repeat
  set, Clear. The current preset is ticked.
-->
<script lang="ts">
  import PhoneMenu from './PhoneMenu.svelte';
  import PhoneMenuRow from './PhoneMenuRow.svelte';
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
</script>

<PhoneMenu bind:open {anchor} label="Repeat" align="end">
  <div class="flex w-[min(21rem,calc(100vw-4rem))] flex-col">
    {#each presets as p (p.key)}
      <PhoneMenuRow checked={!custom && current === p.key} tick="text-hue-todo" onclick={() => pick(p.rule)}>
        <span>{p.label}</span>
      </PhoneMenuRow>
    {/each}
    <PhoneMenuRow
      checked={custom}
      tick="text-hue-todo"
      onclick={() => {
        open = false;
        oncustom();
      }}
    >
      <span>Custom…</span>
    </PhoneMenuRow>
    {#if rule}
      <hr class="mx-3 my-1 border-line" />
      <PhoneMenuRow class="font-semibold text-hue-todo!" onclick={() => pick(null)}>Clear</PhoneMenuRow>
    {/if}
  </div>
</PhoneMenu>
