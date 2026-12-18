<!--
  NextRow: one item of Next, as Home's Next card and the Reflection view show it. The line is a
  button that opens its Entry or Task (plain text when it is about neither). Where it can be
  dismissed, a phone swipes the row sideways (a screen reader on a phone still reaches the button);
  the row opts out of the Module pager so its swipe is its own.
  With a `context` (which Reflection or So far it is in) an unhandled row can be acted on, and every
  action is visible, never behind hover: one wrapping line under the item with its Proposal chip
  first (a small accent button), then quiet muted icon-and-word buttons (Reply, the kind's own,
  Ask AI; `rowActions` orders them) and a quiet × to dismiss last. A right-click (desktop) or a
  long-press (phone) opens the same actions as a menu, with Open first. A handled item is faint
  and says what was done, with Open and Undo, and shows no actions. Reply opens a small box under
  the row; Make it a Task opens the Quick add box (a small box here when Todo has none).
-->
<script lang="ts">
  import Check from '~icons/lucide/check';
  import CalendarClock from '~icons/lucide/calendar-clock';
  import CircleSlash from '~icons/lucide/circle-slash';
  import ArrowUpRight from '~icons/lucide/arrow-up-right';
  import ListPlus from '~icons/lucide/list-plus';
  import Reply from '~icons/lucide/reply';
  import Sparkles from '~icons/lucide/sparkles';
  import X from '~icons/lucide/x';
  import type { NextItem } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import type { MenuAnchor, MenuItem } from '../../lib/ui/Menu.svelte';
  import { LongPress } from '../../lib/long-press';
  import { claimGesture } from '../../lib/pager-guard';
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
    menuActions,
    type NextAction,
    type NextContext,
    proposalLabel,
    rowActions,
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
  let menuAnchor = $state.raw<MenuAnchor | null>(null);
  let pickerOpen = $state(false);
  let pickerAnchor = $state<HTMLElement | null>(null);
  let composing = $state<{ mode: 'reply' | 'task'; initial: string } | null>(null);
  let applying = $state(false);

  const canDismiss = $derived(!!ondismiss);
  const room = $derived({ canDismiss, hasOpen: !!onopen });
  const quiet = $derived(actionable && !handled && !!context);
  const inRow = $derived(quiet ? rowActions(item, room) : []);

  /** An action's button in the row, if it has one: where focus and the picker go back to or hang off. */
  const buttonOf = (action: NextAction | 'proposal'): HTMLElement | null =>
    row?.querySelector<HTMLElement>(`[data-action="${action}"]`) ?? null;

  const reply = () => (composing = { mode: 'reply', initial: '' });
  const reschedule = () => {
    pickerAnchor = buttonOf('reschedule') ?? row;
    pickerOpen = true;
  };

  /** What each action reads as and does, shared by the row's buttons and the menu. */
  const own = $derived.by((): Record<Exclude<NextAction, 'dismiss'>, MenuItem> | null => {
    if (!context) return null;
    const ctx = context;
    return {
      open: { label: 'Open', icon: ArrowUpRight, onselect: () => onopen?.() },
      reply: { label: 'Reply', icon: Reply, onselect: reply },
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
      reschedule: { label: 'Reschedule', icon: CalendarClock, onselect: reschedule },
      wont_do: {
        label: 'Won\u2019t do',
        icon: CircleSlash,
        onselect: () => void changeTask(item, ctx, { kind: 'wont_do' }),
      },
      ask: { label: 'Ask AI', icon: Sparkles, onselect: () => void askAI(item, ctx) },
    };
  });

  const menu = $derived.by((): MenuItem[] => {
    const defs = own;
    if (!defs || !quiet) return [];
    return menuActions(item, room).flatMap((action): MenuItem[] => {
      if (action === 'dismiss')
        return ondismiss ? [{ label: 'Dismiss', icon: X, separatorBefore: true, onselect: ondismiss }] : [];
      return [defs[action]];
    });
  });

  function openMenu(at: MenuAnchor) {
    if (menuOpen || !quiet) return;
    menuAnchor = at;
    menuOpen = true;
  }

  /** Right-click on desktop, and the long-press Android turns into a context menu. */
  function oncontextmenu(e: MouseEvent) {
    if (!quiet) return;
    // Taken here, so the global guard (which only hides the webview's own menu) leaves it.
    e.preventDefault();
    openMenu(e.clientX === 0 && e.clientY === 0 && row ? row : { x: e.clientX, y: e.clientY });
  }

  // Where the platform has no context menu for touch, a long-press stands in for it.
  const press = new LongPress({
    onpress: (x, y) => {
      claimGesture(row);
      openMenu({ x, y });
    },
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

  function pressDown(e: PointerEvent) {
    // The action buttons keep their own tap; the line and the row's blank space are held.
    if (!quiet || !touchLike(e) || (e.target as Element).closest('[data-actions]')) return;
    press.start(e.clientX, e.clientY);
  }

  function move(e: PointerEvent) {
    if (!touchLike(e)) return;
    press.move(e.clientX, e.clientY);
    if (!start) return;
    const dx = e.clientX - start.x;
    axis ??= lockAxis(dx, e.clientY - start.y);
    if (axis !== 'x') return;
    press.cancel(); // a swipe is not a hold
    dragging = true;
    swiped = true;
    offset = swipeOffset(dx, row?.offsetWidth ?? 300);
  }

  function up() {
    press.cancel();
    if (start && axis === 'x' && dismissOnRelease(offset)) ondismiss?.();
    cancel();
  }

  function cancel() {
    press.cancel();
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
    {oncontextmenu}
    onpointerdown={(e) => {
      down(e);
      pressDown(e);
    }}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={cancel}
    onclickcapture={(e) => {
      // The lift after a long-press or a swipe is not a tap.
      if (!swiped && !press.fired) return;
      swiped = false;
      press.fired = false;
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
    {#if ondismiss && !quiet}
      <span
        class="shrink-0 transition-opacity duration-(--dur) ease-out {viewport.isPhone
          ? 'sr-only'
          : 'opacity-0 group-focus-within:opacity-100 desktop:group-hover:opacity-100'}"
      >
        <IconButton icon={X} label="Dismiss: {item.line}" tip="Dismiss" size="sm" variant="quiet" class="phone:size-11" onclick={ondismiss} />
      </span>
    {/if}
    </div>
    {#if quiet && own}
      <div
        data-actions
        class="mt-1.5 flex min-w-0 flex-wrap items-center gap-x-1 gap-y-1 {proposal ? '' : '-ml-2'}"
      >
        {#if proposal}
          <Button
            size="sm"
            variant="secondary"
            disabled={applying}
            data-action={proposal.kind === 'journal_prompt' ? 'reply' : 'proposal'}
            class="mr-0.5 max-w-full text-hue-ai! phone:h-11 phone:px-3.5"
            onclick={() => void tapProposal()}
          >
            <span class="truncate">{'\u2726 ' + proposalLabel(proposal, context?.today ?? '')}</span>
          </Button>
        {/if}
        {#each inRow as action (action)}
          {#if action === 'dismiss'}
            <span class="ml-auto">
              <IconButton
                icon={X}
                label="Dismiss: {item.line}"
                tip="Dismiss"
                size="sm"
                variant="quiet"
                class="phone:size-11"
                onclick={ondismiss}
              />
            </span>
          {:else}
            {@const def = own[action]}
            <Button
              size="sm"
              variant="ghost"
              data-action={action}
              aria-label="{def.label}: {item.line}"
              class="text-muted! font-medium hover:text-ink! px-2 phone:h-11 phone:px-3"
              onclick={def.onselect}
            >
              {#if def.icon}<def.icon class="size-3.5 shrink-0 phone:size-4" />{/if}
              <span>{def.label}</span>
            </Button>
          {/if}
        {/each}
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
          onclick={() => void undoHandled(item, context)}>Undo</TextLink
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
          returnFocus(buttonOf('reply') ?? buttonOf('proposal'));
        }}
      />
    {/if}
  </div>
  {#if context}
    <ActionMenu
      bind:open={menuOpen}
      anchor={menuAnchor}
      items={menu}
      label="Actions"
      returnFocus={buttonOf('reply') ?? buttonOf('proposal') ?? row}
    />
    {#if pickerOpen}
      <NextReschedule
        anchor={pickerAnchor}
        onpick={(date) => void changeTask(item, context, { kind: 'reschedule', date })}
        onclose={() => {
          pickerOpen = false;
          returnFocus(pickerAnchor);
        }}
      />
    {/if}
  {/if}
</ListRow>
