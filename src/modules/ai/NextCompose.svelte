<!--
  NextCompose: the small box under a Next row, for a Reply (an Entry for today's Page) or a new Task
  from an Intention ("Make it a Task", pre-filled with the line). On a desktop Enter or ⌘Enter saves
  (Shift+Enter adds a line to a Reply); on a phone Enter adds a line and Save saves, like the AI
  composer. Esc cancels. On a phone the box is a bottom Sheet, which rides above the keyboard like
  the Quick add card, with the field focused as it opens. Typing in it never reaches the page's bare keys (R, D/W/M, ← →, . and /).
-->
<script lang="ts">
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import Button from '../../lib/ui/Button.svelte';
  import { revealInScroller } from '../../lib/ui/reveal';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { viewport } from '../../lib/viewport.svelte';

  interface Props {
    mode: 'reply' | 'task';
    /** What the box starts with (the line for a Task, a journal prompt's question for a Reply). */
    initial?: string;
    /** Saves; resolves false when it failed, and the box stays. */
    onsave: (text: string) => Promise<boolean>;
    oncancel: () => void;
  }

  let { mode, initial = '', onsave, oncancel }: Props = $props();

  // The box starts with `initial` and then belongs to the person.
  // svelte-ignore state_referenced_locally
  let text = $state(initial);
  let ref = $state<HTMLTextAreaElement | null>(null);
  let saving = $state(false);

  const reply = $derived(mode === 'reply');
  const label = $derived(reply ? 'Your reply' : 'Task name');
  const empty = $derived(text.trim() === '');

  // On a desktop the box opens inline and can sit below the fold: bring it into view.
  let boxEl = $state<HTMLElement | null>(null);
  $effect(() => {
    if (boxEl && !viewport.isPhone) revealInScroller(boxEl);
  });

  // Focus once the field exists (on a phone it appears with the Sheet), caret at the end.
  let focused = false;
  $effect(() => {
    if (!ref || focused) return;
    focused = true;
    ref.focus();
    ref.setSelectionRange(text.length, text.length);
  });

  async function save() {
    if (empty || saving) return;
    saving = true;
    const done = await onsave(text);
    saving = false;
    if (!done) ref?.focus();
  }

  function keydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      oncancel();
    } else if (e.key === 'Enter' && !viewport.isPhone && (!reply || !e.shiftKey)) {
      e.preventDefault();
      void save();
    } else if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      void save();
    }
  }
</script>

{#snippet box()}
<div
  bind:this={boxEl}
  data-no-pager
  class={viewport.isPhone ? 'flex flex-col gap-2 px-1 pb-2' : 'mt-1 mb-2 flex flex-col gap-2 rounded-md border border-line bg-surface px-3 py-2'}
>
  <div class="rounded-md border border-line bg-surface p-2 transition-colors duration-(--dur) ease-out focus-within:border-accent">
  <AutoTextarea
    bind:ref
    bind:value={text}
    {label}
    multiline={reply}
    enterBreaks={reply && viewport.isPhone}
    maxHeight={160}
    data-bare
    placeholder={reply ? 'Write your reply…' : 'Task name'}
    class="min-h-6 px-2 py-1 font-content leading-[1.45]"
    onkeydown={keydown}
  />
  </div>
  <div class="flex items-center justify-end gap-2">
    {#if !viewport.isPhone}
      <span class="mr-auto text-xs text-muted">
        {reply ? 'Enter saves \u00b7 Shift+Enter adds a line \u00b7 Esc cancels' : 'Enter adds \u00b7 Esc cancels'}
      </span>
    {/if}
    <Button size="sm" variant="ghost" class="phone:h-11" onclick={oncancel}>Cancel</Button>
    <Button size="sm" variant="primary" class="phone:h-11" disabled={empty || saving} onclick={() => void save()}
      >{reply ? 'Save' : 'Add Task'}</Button
    >
  </div>
</div>
{/snippet}

{#if viewport.isPhone}
  <Sheet open title={reply ? 'Reply' : 'New Task'} onclose={oncancel} autoFocus={false}>
    {@render box()}
  </Sheet>
{:else}
  {@render box()}
{/if}
