<!--
  NextActions: the always-visible line under an unhandled Next item. Its Proposal chip comes first
  (a small accent button), then quiet muted icon-and-word buttons in the order `rowActions` gives,
  and the caller's Dismiss × last, pushed to the end. It wraps on a narrow phone.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { NextItem, Proposal } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import type { NextAction } from './next-handled';
  import { proposalLabel } from './next-handled';

  interface Props {
    item: Pick<NextItem, 'line'>;
    /** The Proposal chip, when the item has one that is not handled. */
    proposal: Proposal | null;
    today: string;
    applying: boolean;
    onproposal: () => void;
    /** Ordered ids from `rowActions`. */
    actions: NextAction[];
    actionItems: Record<Exclude<NextAction, 'dismiss'>, MenuItem>;
    /** The Dismiss × (the caller's, so its look is one); drawn where `actions` has 'dismiss'. */
    dismiss?: Snippet;
  }

  let { item, proposal, today, applying, onproposal, actions, actionItems, dismiss }: Props =
    $props();
</script>

<!--
  The chip and the ghost buttons share one padding (px-2.5, px-3 on a phone). With no chip the line
  is pulled left by that padding, so the first word lines up with the item's text and only its
  hover tint reaches out.
-->
<div
  data-actions
  class="mt-1.5 flex min-w-0 flex-wrap items-center gap-x-1 gap-y-1 {proposal ? '' : '-ml-2.5 phone:-ml-3'}"
>
  {#if proposal}
    <Button
      size="sm"
      variant="secondary"
      disabled={applying}
      data-action="proposal"
      data-reply-target={proposal.kind === 'journal_prompt' ? '' : undefined}
      class="max-w-full text-hue-ai! phone:h-11 phone:px-3"
      onclick={onproposal}
    >
      <span class="truncate">{'\u2726 ' + proposalLabel(proposal, today)}</span>
    </Button>
  {/if}
  {#each actions as action (action)}
    {#if action === 'dismiss'}
      <span class="ml-auto">{@render dismiss?.()}</span>
    {:else}
      {@const entry = actionItems[action]}
      <Button
        size="sm"
        variant="ghost"
        data-action={action}
        data-reply-target={action === 'reply' ? '' : undefined}
        aria-label="{entry.label}: {item.line}"
        class="text-muted! font-medium hover:text-ink! phone:h-11 phone:px-3"
        onclick={entry.onselect}
      >
        {#if entry.icon}<entry.icon class="size-3.5 shrink-0 phone:size-4" />{/if}
        <span>{entry.label}</span>
      </Button>
    {/if}
  {/each}
</div>
