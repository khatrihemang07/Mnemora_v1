<!--
  NextRow: one item of Next, as Home's Next card and the Reflection view show it. The line is a
  button that opens its Entry or Task (plain text when it is about neither). Where it can be
  dismissed, a desktop shows × on hover and focus; a phone swipes the row sideways (a screen reader
  on a phone still reaches the button). The row opts out of the Module pager so its swipe is its own.
  With a `context` (which Reflection or So far it is in) the row can be acted on: its Proposal is one
  small accent button under the line, and a ⋯ button (always there on a phone, on hover and focus on
  a desktop) opens the kind's actions plus Reply and Ask AI. A handled item is faint and says what
  was done, with Open and Undo. Reply opens a small box under the row; Make it a Task opens the Quick add box (a small box here when Todo has none).
-->
<script lang="ts">
  import Check from '~icons/lucide/check';
  import CalendarClock from '~icons/lucide/calendar-clock';
  import CircleSlash from '~icons/lucide/circle-slash';
  import Ellipsis from '~icons/lucide/ellipsis';
  import ListPlus from '~icons/lucide/list-plus';
  import Reply from '~icons/lucide/reply';
  import Sparkles from '~icons/lucide/sparkles';
  import X from '~icons/lucide/x';
  import type { NextItem } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import { lockAxis } from '../../lib/swipe';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import ActionMenu from './ActionMenu.svelte';
  import { returnFocus } from './focus';
  import {
    alreadyDone,
    applyProposal,
    askAI,
    changeTask,
    makeTask,
    makeTaskFromTitle,
    openHandled,
    saveReply,
    undoHandled,
  } from './next-actions';
  import {
    fixedActions,
    handledLine,
    handledOpens,
    type NextContext,
    proposalLabel,
  } from './next-handled';
  import { handledOverlay } from './next-overlay.svelte';
  import NextCompose from './NextCompose.svelte';
  import NextReschedule from './NextReschedule.svelte';
  import { dismissOnRelease, swipeOffset } from './swipe-dismiss';

  interface Props {
    item: NextItem;
    /** Opens what the item is about; none when it is about nothing in particular. */
    onopen?: () => void;
    /** Dismisses the item; none where Next cannot be dismissed (a past Reflection). */
    ondismiss?: () => void;
    /** The Reflection or So far the item is in: without it the row cannot be acted on. */
    context?: NextContext | null;
  }

  let { item, onopen, ondismiss, context = null }: Props = $props();

  const handled = $derived(handledOverlay.of(item));
  const proposal = $derived(handled || !context ? null : (item.proposal ?? null));
  const actionable = $derived(context !== null && !!item.key);

  let menuOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | null>(null);
  let pickerOpen = $state(false);
  let composing = $state<{ mode: 'reply' | 'task'; initial: string } | null>(null);
  let applying = $state(false);

  const menu = $derived.by((): MenuItem[] => {
    if (!context) return [];
    const ctx = context;
    const own: Record<string, MenuItem> = {
      make_task: {
        label: 'Make it a Task',
        icon: ListPlus,
        // The real Quick add box; the small one here is only for when Todo has none.
        onselect: () => {
          if (!makeTask(item, ctx)) composing = { mode: 'task', initial: item.line };
        },
      },
      already_done: { label: 'Already done', icon: Check, onselect: () => void alreadyDone(item, ctx) },
      done: { label: 'Done', icon: Check, onselect: () => void changeTask(item, ctx, { kind: 'done' }) },
      reschedule: { label: 'Reschedule', icon: CalendarClock, onselect: () => (pickerOpen = true) },
      wont_do: {
        label: 'Won\u2019t do',
        icon: CircleSlash,
        onselect: () => void changeTask(item, ctx, { kind: 'wont_do' }),
      },
    };
    return [
      ...fixedActions(item).flatMap((action) => (own[action] ? [own[action]] : [])),
      {
        label: 'Reply',
        icon: Reply,
        separatorBefore: fixedActions(item).length > 0,
        onselect: () => (composing = { mode: 'reply', initial: '' }),
      },
      { label: 'Ask AI', icon: Sparkles, onselect: () => askAI(item, ctx) },
    ];
  });

  async function tapProposal() {
    if (!context || !item.proposal || applying) return;
    if (item.proposal.kind === 'journal_prompt') {
      composing = { mode: 'reply', initial: item.proposal.text };
      return;
    }
    applying = true;
    await applyProposal(item, context);
    applying = false;
  }

  async function save(text: string): Promise<boolean> {
    if (!context || !composing) return false;
    const done =
      composing.mode === 'reply'
        ? await saveReply(item, context, text)
        : await makeTaskFromTitle(item, context, text.replace(/\s+/g, ' ').trim());
    if (done) composing = null;
    return done;
  }

  let row = $state<HTMLElement | null>(null);
  /** The row's sideways offset while a finger drags it, and the finger's start. */
  let offset = $state(0);
  let dragging = $state(false);
  let start: { x: number; y: number } | null = null;
  let axis: 'x' | 'y' | null = null;
  /** A swipe was made: the click that follows the lift is not a tap. */
  let swiped = false;

  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

  function down(e: PointerEvent) {
    if (!ondismiss || !touchLike(e)) return;
    start = { x: e.clientX, y: e.clientY };
    axis = null;
    swiped = false;
  }

  function move(e: PointerEvent) {
    if (!start || !touchLike(e)) return;
    const dx = e.clientX - start.x;
    axis ??= lockAxis(dx, e.clientY - start.y);
    if (axis !== 'x') return;
    dragging = true;
    swiped = true;
    offset = swipeOffset(dx, row?.offsetWidth ?? 300);
  }

  function up() {
    if (start && axis === 'x' && dismissOnRelease(offset)) ondismiss?.();
    cancel();
  }

  function cancel() {
    start = null;
    axis = null;
    dragging = false;
    offset = 0;
  }
</script>

<ListRow padded={false} interactive={false} class="group overflow-x-clip">
  <div
    bind:this={row}
    role="presentation"
    data-no-pager={ondismiss ? '' : undefined}
    class="flex flex-col rounded-md px-2.5 py-2 phone:py-2.5 {ondismiss ? 'phone:touch-pan-y' : ''}
      {dragging ? '' : 'transition-transform duration-(--dur) ease-out'}"
    style:transform={offset === 0 ? undefined : `translateX(${offset}px)`}
    style:opacity={offset === 0 ? undefined : String(1 - Math.abs(offset) / 400)}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={cancel}
    onclickcapture={(e) => {
      if (!swiped) return;
      swiped = false;
      e.stopPropagation();
      e.preventDefault();
    }}
  >
    <div class="flex items-start gap-1">
    {#if onopen}
      <TextLink
        data-user-text
        class="min-w-0 flex-1 font-content leading-[1.45] [overflow-wrap:anywhere] phone:relative phone:before:absolute phone:before:inset-x-0 phone:before:-inset-y-3 phone:before:content-[''] {handled ? 'opacity-60' : ''}"
        onclick={onopen}
      >
        {item.line}
      </TextLink>
    {:else}
      <p
        data-user-text
        class="min-w-0 flex-1 font-content leading-[1.45] [overflow-wrap:anywhere] {handled ? 'text-faint' : 'text-ink'}"
      >
        {item.line}
      </p>
    {/if}
    {#if actionable && !handled}
      <span
        class="shrink-0 transition-opacity duration-(--dur) ease-out {viewport.isPhone || menuOpen
          ? ''
          : 'opacity-0 group-focus-within:opacity-100 desktop:group-hover:opacity-100'}"
      >
        <IconButton
          bind:ref={menuButton}
          icon={Ellipsis}
          label="Actions: {item.line}"
          size="sm"
          variant="quiet"
          class="phone:size-11"
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          onclick={() => (menuOpen = !menuOpen)}
        />
      </span>
    {/if}
    {#if ondismiss}
      <span
        class="shrink-0 transition-opacity duration-(--dur) ease-out {viewport.isPhone
          ? 'sr-only'
          : 'opacity-0 group-focus-within:opacity-100 desktop:group-hover:opacity-100'}"
      >
        <IconButton icon={X} label="Dismiss: {item.line}" tip="Dismiss" size="sm" variant="quiet" class="phone:size-11" onclick={ondismiss} />
      </span>
    {/if}
    </div>
    {#if proposal}
      <div class="mt-1 min-w-0">
        <Button
          size="sm"
          variant="secondary"
          disabled={applying}
          class="max-w-full text-hue-ai! phone:h-11"
          onclick={() => void tapProposal()}
        >
          <span class="truncate">{'\u2726 ' + proposalLabel(proposal, context?.today ?? '')}</span>
        </Button>
      </div>
    {/if}
    {#if handled && context}
      <p class="relative mt-1 flex flex-wrap items-center gap-x-1.5 text-xs text-muted" role="status">
        <span>✓ {handledLine(handled)}</span>
        {#if handledOpens(handled)}
          <span aria-hidden="true">·</span>
          <TextLink
            class="font-semibold underline underline-offset-2 phone:inline-flex phone:min-h-11 phone:min-w-11 phone:items-center phone:justify-center phone:px-1"
            onclick={() => openHandled(handled)}>Open</TextLink
          >
        {/if}
        <span aria-hidden="true">·</span>
        <TextLink
          class="font-semibold underline underline-offset-2 phone:inline-flex phone:min-h-11 phone:min-w-11 phone:items-center phone:justify-center phone:px-1"
          onclick={() => void undoHandled(item, context, handled)}>Undo</TextLink
        >
      </p>
    {/if}
    {#if composing}
      <NextCompose
        mode={composing.mode}
        initial={composing.initial}
        onsave={save}
        oncancel={() => {
          composing = null;
          returnFocus(menuButton);
        }}
      />
    {/if}
  </div>
  {#if context}
    <ActionMenu bind:open={menuOpen} anchor={menuButton} items={menu} label="Actions" />
    {#if pickerOpen}
      <NextReschedule
        anchor={menuButton}
        onpick={(date) => void changeTask(item, context, { kind: 'reschedule', date })}
        onclose={() => {
          pickerOpen = false;
          returnFocus(menuButton);
        }}
      />
    {/if}
  {/if}
</ListRow>
