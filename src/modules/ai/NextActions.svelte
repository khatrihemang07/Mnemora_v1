<!--
  NextActions: the always-visible line under an unhandled Next item. Its Proposal chip comes first
  (a small accent button), then Reply and Ask AI (icon and word), the kind's own actions as bare
  icons with tooltips, and the caller's Dismiss × right after them, all in the same muted colour.
  `rowActions` gives the order. It wraps on a narrow phone.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { NextItem, Proposal } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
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

  /** The actions with a word beside their icon; the kind's own are icons with a tooltip. */
  const WORDS = new Set<NextAction>(['reply', 'ask']);
  /** A phone's hit area: 44px tall round a 28px button, as wide as the button, so none overlap. */
  const HIT =
    "phone:relative phone:before:absolute phone:before:inset-x-0 phone:before:-inset-y-2 phone:before:content-['']";
  /** A bare icon is 44px wide on a phone (its glyph centred), with no gap to the next. */
  const ICON = `${HIT} phone:w-11`;

  let { item, proposal, today, applying, onproposal, actions, actionItems, dismiss }: Props =
    $props();
</script>

<!--
  Every item is 28px tall and 4px apart; a phone makes the hit area 44px tall (and a little wider)
  with a pseudo-element, so the row stays as tight as on a desktop. Each ghost item insets its
  glyph 6px (px-1.5; an icon-only one is 28px wide round a 16px icon), so the line is pulled left
  by 6px and every wrapped line starts its first glyph on the item's text edge; the chip, a
  bordered box, is pushed back in so its edge lines up with the text instead. On a desktop the
  chip shares the line with the actions (`contents` lets them flow beside it); on a phone the chip
  has its line and the actions one line under it (a Task's: Reply about 66px, Ask AI about 68px,
  four 44px icons, about 310px of the ~350px a 390px phone has). The chip's max width leaves room
  for the 6px it is pushed in by, so it never passes the column's right edge.
-->
<div data-actions class="mt-1 -ml-1.5 flex min-w-0 flex-wrap items-center gap-1">
  {#if proposal}
    <Button
      size="sm"
      variant="secondary"
      disabled={applying}
      data-action="proposal"
      data-reply-target={proposal.kind === 'journal_prompt' ? '' : undefined}
      class="ml-1.5 max-w-[calc(100%-0.375rem)] text-hue-ai! phone:relative phone:before:absolute phone:before:-inset-x-1 phone:before:-inset-y-1 phone:before:content-['']"
      onclick={onproposal}
    >
      <span class="truncate">{'\u2726 ' + proposalLabel(proposal, today)}</span>
    </Button>
  {/if}
  <div class="contents phone:flex phone:basis-full phone:items-center phone:gap-0">
    {#each actions as action (action)}
      {#if action === 'dismiss'}
        {@render dismiss?.()}
      {:else}
        {@const entry = actionItems[action]}
        {#if WORDS.has(action)}
          <Button
            size="sm"
            variant="ghost"
            data-action={action}
            data-reply-target={action === 'reply' ? '' : undefined}
            aria-label="{entry.label}: {item.line}"
            class="px-1.5! text-muted! font-medium hover:text-ink! {HIT}"
            onclick={entry.onselect}
          >
            {#if entry.icon}<entry.icon class="size-4 shrink-0" />{/if}
            <span>{entry.label}</span>
          </Button>
        {:else if entry.icon}
          <IconButton
            icon={entry.icon}
            label="{entry.label}: {item.line}"
            tip={entry.label}
            size="sm"
            data-action={action}
            class={ICON}
            onclick={entry.onselect}
          />
        {/if}
      {/if}
    {/each}
  </div>
</div>
