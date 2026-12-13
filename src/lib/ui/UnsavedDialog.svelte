<!--
  UnsavedDialog: "Save / Discard / Cancel" before leaving work that has unsaved changes (Settings,
  a Task title being typed). The caller owns the question: `onsave`, `ondiscard` and `oncancel`
  (also Esc, and a click outside) say what happens; `saveDisabled` greys Save when it cannot work
  yet. `cancelLabel` renames the way back ("Keep editing"). `todo` paints Save in the Todo teal, for
  questions raised from the Todo module. Opened by pointer or touch (always on a phone) no button
  takes focus; opened by a key the first one does.
-->
<script lang="ts">
  import { viewport } from '../viewport.svelte';
  import Button from './Button.svelte';
  import Dialog from './Dialog.svelte';
  import { keyboardWasLastInput, trackPointerType } from './tooltip-gate';

  interface Props {
    open: boolean;
    title: string;
    body?: string;
    saveLabel?: string;
    cancelLabel?: string;
    saveDisabled?: boolean;
    onsave: () => void;
    ondiscard: () => void;
    oncancel: () => void;
    /** Lift above a Sheet it is opened from. */
    overSheet?: boolean;
    todo?: boolean;
  }
  let {
    open,
    title,
    body,
    saveLabel = 'Save',
    cancelLabel = 'Cancel',
    saveDisabled = false,
    onsave,
    ondiscard,
    oncancel,
    overSheet = false,
    todo = false,
  }: Props = $props();

  trackPointerType();
  const quietOpen = () => viewport.isPhone || !keyboardWasLastInput();
</script>

<Dialog {open} {title} description={body} {overSheet} {quietOpen} onclose={oncancel}>
  {#snippet actions()}
    <Button variant="ghost" onclick={oncancel}>{cancelLabel}</Button>
    <Button variant="secondary" onclick={ondiscard}>Discard</Button>
    <Button variant={todo ? 'todo' : 'primary'} disabled={saveDisabled} onclick={onsave}>{saveLabel}</Button>
  {/snippet}
</Dialog>
