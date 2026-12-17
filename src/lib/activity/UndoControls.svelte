<!-- UndoControls: Undo for a row (an icon button, shown on hover or focus of its group; on a phone
     only where `always` is set, as the History sheet's) and, on an Undo row that replaced later
     changes, one "Use mine instead" that keeps all of them. -->
<script lang="ts">
  import Undo2 from '~icons/lucide/undo-2';
  import type { ActivityRowView } from '../ipc/bindings';
  import IconButton from '../ui/IconButton.svelte';
  import { changeText, undoSubject, USE_MINE } from './undo';
  import { undoChange, useInstead } from './undo-actions.svelte';

  interface Props {
    row: ActivityRowView;
    /** Always visible, 44px on a phone (the History panel); else on hover or focus, desktop only. */
    always?: boolean;
  }
  let { row, always = false }: Props = $props();
  const what = $derived(changeText(row));
  /** The toast names the item, not the change. */
  const subject = $derived(undoSubject(row));
  /** What this Undo replaced of a later change, read from the log with the row: it survives a reload. */
  const clashes = $derived(row.undoes ? row.clashes : []);
</script>

{#if row.undoable && !row.undone}
  <span
    class="shrink-0 transition-opacity duration-(--dur) ease-out {always
      ? 'phone:[&_button]:size-11'
      : 'phone:hidden desktop:opacity-0 desktop:group-hover:opacity-100 focus-within:opacity-100'}"
  >
    <IconButton
      icon={Undo2}
      label="Undo {what}"
      size="sm"
      variant="ghost"
      tooltip={!always}
      onclick={(e: MouseEvent) => {
        e.stopPropagation();
        void undoChange(row.record, subject);
      }}
      onkeydown={(e: KeyboardEvent) => e.stopPropagation()}
    />
  </span>
{/if}
{#if clashes.length > 0}
  <button
    type="button"
    class="cursor-pointer rounded-sm text-xs font-semibold text-accent hover:underline phone:-my-2 phone:min-h-11 phone:min-w-11"
    onclick={(e) => {
      e.stopPropagation();
      void useInstead(
        row.record,
        clashes.map((c) => c.field),
        subject,
      );
    }}
    onkeydown={(e) => e.stopPropagation()}
  >
    {USE_MINE}
  </button>
{/if}
