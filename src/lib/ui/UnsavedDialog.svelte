<!--
  UnsavedDialog: "Save / Discard / Cancel" before leaving work that has unsaved changes (Settings,
  a Task title being typed). The caller owns the question: `onsave`, `ondiscard` and `oncancel`
  (also Esc, and a click outside) say what happens; `saveDisabled` greys Save when it cannot work
  yet. `cancelLabel` renames the way back ("Keep editing").
-->
<script lang="ts">
  import Button from './Button.svelte';
  import Dialog from './Dialog.svelte';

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
  }: Props = $props();
</script>

<Dialog {open} {title} description={body} {overSheet} onclose={oncancel}>
  {#snippet actions()}
    <Button variant="ghost" onclick={oncancel}>{cancelLabel}</Button>
    <Button variant="secondary" onclick={ondiscard}>Discard</Button>
    <Button variant="primary" disabled={saveDisabled} onclick={onsave}>{saveLabel}</Button>
  {/snippet}
</Dialog>
