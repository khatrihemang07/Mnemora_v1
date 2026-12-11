<!--
  TaskNotesCard: the phone Task sheet's Notes, rendered Markdown in a card, cut to four lines with an
  accent "Show more" / "Show less" (shown only when the notes are longer). Ticking a checklist item
  works in place (`ontoggle`); tapping the text, not a box or a link, opens Edit task in the notes
  (`onedit`).
-->
<script lang="ts">
  import { tick } from 'svelte';
  import AlignLeft from '~icons/lucide/align-left';
  import MarkdownView from '../../lib/ui/MarkdownView.svelte';

  interface Props {
    notes: string;
    ontoggle: (line: number, checked: boolean) => void;
    onedit: () => void;
  }
  let { notes, ontoggle, onedit }: Props = $props();

  let open = $state(false);
  let body = $state<HTMLElement | null>(null);
  // Whether the notes run past four lines: measured with the clamp on, so it holds while open too.
  let long = $state(false);

  $effect(() => {
    void notes;
    const el = body;
    if (!el) return;
    const measure = () => {
      if (!open) long = el.scrollHeight > el.clientHeight + 2;
    };
    void tick().then(measure);
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  });

  /** Opens Edit task unless the tap was on a checklist row or a link (they do their own thing). */
  function tap(e: MouseEvent) {
    const t = e.target as Element;
    if (t.closest('a, [role="checkbox"], input, label, button')) return;
    onedit();
  }
</script>

<div class="flex items-start gap-4 rounded-md border border-line bg-surface-2 px-4 pt-3.5 pb-1.5 shadow-card">
  <AlignLeft class="mt-1 size-5 shrink-0 text-muted" />
  <div class="min-w-0 flex-1">
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- the "Edit task" action is reachable from the title and the chips; this is a bigger target for touch -->
    <div
      bind:this={body}
      onclick={tap}
      class="selectable cursor-text font-content text-md leading-[1.55] [overflow-wrap:anywhere] {open ? '' : 'line-clamp-4'}"
    >
      <MarkdownView source={notes} {ontoggle} />
    </div>
    {#if long || open}
      <button
        type="button"
        onclick={() => (open = !open)}
        class="flex min-h-11 cursor-pointer items-center text-sm font-medium text-accent"
      >
        {open ? 'Show less' : 'Show more'}
      </button>
    {:else}
      <div class="h-3"></div>
    {/if}
  </div>
</div>
