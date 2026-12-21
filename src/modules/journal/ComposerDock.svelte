<!--
  ComposerDock: the writing box docked at the bottom of the Journal, as wide as the text column.
  It is EntryComposer (which holds the writing, saving, finishing and discarding rules) wired to the
  Journal: the date chip is the nav's `composerDate`, a finished Entry slides into its Page (it is
  hidden from the feed until then), ↑ in an empty box hands the keyboard focus to the newest Entry (so does Esc, which keeps the text),
  and leaving with text that failed to save asks first. On a phone, Back finishes what you are writing instead of leaving the Journal.
-->
<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { blockNavigation, interceptBack } from '../../lib/router';
  import { viewport } from '../../lib/viewport.svelte';
  import EntryComposer from './EntryComposer.svelte';
  import { type ActiveEditor, journalLeaveGuard, useEditing } from './editing.svelte';
  import { useFocus } from './focus.svelte';
  import { useNav } from './navigation.svelte';
  import { invalidateJournal } from './queries';

  let { class: cls = '' }: { class?: string } = $props();

  const editing = useEditing();
  const nav = useNav();
  const focus = useFocus();
  let text = $state('');
  let error = $state<unknown>(null);
  let focused = $state(false);
  let composer = $state<ReturnType<typeof EntryComposer> | null>(null);
  // The editor that last had focus: the phone bar drives it, and it stops being "active" with this box.
  let editor: ActiveEditor | null = null;

  onMount(() => {
    nav.focusComposer = () => composer?.focus();
    nav.compose = () => {
      // Text already written keeps its date; an empty box starts on Today.
      if (!composer?.hasContent()) nav.composerDate = null;
      composer?.focus();
    };
    return () => {
      nav.focusComposer = null;
      nav.compose = null;
    };
  });

  onDestroy(() => {
    if (editing.active === editor) editing.active = null;
  });

  // Text that failed to save is the one thing worth asking about before leaving.
  $effect(() => {
    if (error === null || !text.trim()) return;
    return blockNavigation(() => journalLeaveGuard.ask());
  });

  // On a phone, Back finishes what you are writing instead of leaving the Journal.
  $effect(() => {
    if (!viewport.isPhone || !focused || !text.trim()) return;
    return interceptBack(() => void composer?.finish());
  });

  /** Esc: the draft stays (it is saved as the box loses focus) and the newest Entry on the Page in view takes the focus. */
  async function leaveToFeed() {
    if (!(await focus.fromView())) composer?.blur();
  }

  /**
   * ↑ with the caret on the box's first line (capture phase, before the editor treats it as a caret
   * move) leaves for the newest Entry; what is written stays. An open slash menu keeps its ↑.
   */
  function onkeydowncapture(e: KeyboardEvent) {
    if (e.key !== 'ArrowUp' || e.isComposing) return;
    if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
    if (document.activeElement?.hasAttribute('aria-activedescendant')) return;
    if (text !== '' && !composer?.caretOnFirstLine()) return;
    e.preventDefault();
    e.stopPropagation();
    void focus.fromComposer();
  }
</script>

<!-- [scrollbar-gutter:stable] reserves the feed scroller's gutter, so the box lines up with the text column. -->
<div class="shrink-0 overflow-y-hidden px-(--pad) pb-(--pad) [scrollbar-gutter:stable] {cls}">
  <div class="page-column">
    <EntryComposer
      bind:this={composer}
      bind:text
      bind:error
      bind:focused
      bind:date={nav.composerDate}
      today={nav.today}
      weekStart={nav.weekStart}
      spellcheck={editing.spellcheck}
      slashValues={editing.slashValues}
      {onkeydowncapture}
      onescape={() => void leaveToFeed()}
      oncreate={(id) => (nav.composingId = id)}
      oninput={() => (editing.arrived = null)}
      onfocuschange={(f, ed) => {
        if (f) {
          editor = ed;
          editing.active = ed;
        } else if (editing.active === ed) editing.active = null;
      }}
      onfinished={async (id, date) => {
        if (id) {
          editing.arrivedDate = date;
          editing.arrived = id;
        }
        await invalidateJournal();
        nav.composingId = null;
      }}
      onleave={async () => {
        await invalidateJournal();
        nav.composingId = null;
      }}
    />
  </div>
</div>
