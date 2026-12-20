<!--
  NextRow: one item of Next, as Home's Next card and the Reflection view show it. The line is a
  button that opens its Entry or Task (plain text when it is about neither). Where it can be
  dismissed, × does it (and the menu); a sideways swipe is left to the Module pager.
  With a `context` (which Reflection or So far it is in) an unhandled row can be acted on, and every
  action is visible, never behind hover: one wrapping line under the item with its Proposal chip
  first (a small accent button), then quiet muted icon-and-word buttons (Reply, the kind's own,
  Ask AI; `rowActions` orders them) and a quiet × to dismiss last. A right-click (desktop) or a
  long-press (phone) opens the same actions as a menu, with Open first (neither starts inside the
  Reply box or over selected text). A handled item is faint
  and says what was done, with Open and Undo, and shows no actions. Reply opens a small box under
  the row; Make it a Task opens the Quick add box (a small box here when Todo has none).
-->
<script lang="ts">
  import { tick } from 'svelte';
  import { CLICK_GUARD_MS } from '../../lib/click-guard';
  import CalendarClock from '~icons/lucide/calendar-clock';
  import Check from '~icons/lucide/check';
  import CircleSlash from '~icons/lucide/circle-slash';
  import X from '~icons/lucide/x';
  import type { NextItem } from '../../lib/ipc/bindings';
  import { LongPress } from '../../lib/long-press';
  import { claimGesture } from '../../lib/pager-guard';
  import { rowStops } from '../../lib/row-stops';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import type { MenuAnchor, MenuItem } from '../../lib/ui/Menu.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { keepsNativeMenu } from '../../shell/context-menu';
  import ActionMenu from './ActionMenu.svelte';
  import { returnFocus } from './focus';
  import { actionItems, menuItems } from './next-action-items';
  import {
    applyProposal,
    changeTask,
    makeTaskFromTitle,
    openHandled,
    saveReply,
    undoHandled,
  } from './next-actions';
  import NextActions from './NextActions.svelte';
  import NextCompose from './NextCompose.svelte';
  import { handledGlyph, handledLine, handledOpens, type NextContext, rowActions } from './next-handled';
  import { contextOpensMenu, movedBeyondSlop, startsPress } from './next-gesture';
  import { handledOverlay } from './next-overlay.svelte';
  import NextReschedule from './NextReschedule.svelte';

  interface Props {
    item: NextItem;
    /** Opens what the item is about; none when it is about nothing in particular. */
    onopen?: () => void;
    /** Dismisses the item; none where this item cannot be dismissed (a So far, or a Slipping or Due item in a Reflection that has not ended). */
    ondismiss?: () => void;
    /** Whether this item can be dismissed here; asked in the row, so no derived lives in the list. */
    candismiss?: () => boolean;
    /** The Reflection or So far the item is in: without it the row cannot be acted on. */
    context?: NextContext | null;
  }

  let { item, onopen, ondismiss, candismiss, context = null }: Props = $props();
  const dismiss = $derived(ondismiss && (candismiss?.() ?? true) ? ondismiss : undefined);

  const handled = $derived(handledOverlay.of(item));
  const proposal = $derived(handled || !context ? null : (item.proposal ?? null));
  /** Whether the action line (and the menu) is there: an unhandled item in a Reflection or So far. */
  const showsActions = $derived(context !== null && !!item.key && !handled);

  let row = $state<HTMLElement | null>(null);
  let menuOpen = $state(false);
  let menuAnchor = $state.raw<MenuAnchor | null>(null);
  let pickerOpen = $state(false);
  let pickerAnchor = $state<HTMLElement | null>(null);
  let composing = $state<{ mode: 'reply' | 'task'; initial: string } | null>(null);
  let applying = $state(false);

  const buttonOf = (selector: string): HTMLElement | null =>
    row?.querySelector<HTMLElement>(selector) ?? null;

  /**
   * Where focus returns after the Reply box or the menu closes: the Reply button (the chip when a
   * "Write about" Proposal stands in for it), else the line. Looked up when asked, never kept.
   */
  function replyButton(): HTMLElement | null {
    const found = buttonOf('[data-reply-target]') ?? buttonOf('[data-line]');
    return found?.isConnected ? found : null;
  }

  const hooks = {
    open: () => onopen?.(),
    reply: () => (composing = { mode: 'reply', initial: '' }),
    reschedule: () => {
      pickerAnchor = buttonOf('[data-action="reschedule"]') ?? row;
      pickerOpen = true;
    },
    taskBox: () => (composing = { mode: 'task', initial: item.line }),
  };
  const items = $derived(context ? actionItems(item, context, hooks) : null);
  const inRow = $derived(showsActions ? rowActions(item, { canDismiss: !!dismiss }) : []);
  const menu = $derived.by((): MenuItem[] =>
    items && showsActions ? menuItems(item, items, dismiss, !!onopen) : [],
  );

  function openMenu(at: MenuAnchor) {
    if (menuOpen || !showsActions) return;
    menuAnchor = at;
    menuOpen = true;
  }

  /** Right-click on desktop, and the long-press Android turns into a context menu. */
  function oncontextmenu(e: MouseEvent) {
    if (!showsActions) return;
    // Android turns a long-press into this event: on an action button it must stay inert.
    if (!contextOpensMenu(e.target, viewport.isPhone)) {
      e.preventDefault();
      return;
    }
    // A field or selected text keeps the webview's own menu (Cut, Copy, Paste, spelling).
    if (keepsNativeMenu(e.target, window.getSelection()?.toString() ?? '')) return;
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
    if (done) {
      composing = null;
      landFocus();
    }
    return done;
  }

  /**
   * Handling an item removes the button that was pressed, and a closing Reply box (a Sheet on a
   * phone, which holds focus until it has gone) takes the field's focus with it: land focus on the
   * handled line's Undo (or Open), or the Reply button again after an Undo. Tried again as the
   * Sheet lets go, and only while focus has nowhere live to be.
   */
  function landFocus() {
    const go = () => {
      const active = document.activeElement;
      const closing = active?.closest('[data-compose], [role="dialog"]');
      if (active && active !== document.body && active.isConnected && !closing) return;
      (buttonOf('[data-undo]') ?? buttonOf('[data-open]') ?? replyButton())?.focus({ preventScroll: true });
    };
    void tick().then(go);
    setTimeout(go, 60);
    setTimeout(go, 400);
  }

  let wasHandled: boolean | null = null;
  $effect(() => {
    const now = !!handled;
    const before = wasHandled;
    wasHandled = now;
    if (before !== null && before !== now) landFocus();
  });

  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

  /** Forgets that a long-press just ended, so no later tap is taken for its lift. */
  const forgetGesture = () => void press.consume();

  /** The click that ends a long-press comes at once or not at all; whatever is left is dropped. */
  let settleTimer: ReturnType<typeof setTimeout> | undefined;
  const settle = () => {
    clearTimeout(settleTimer);
    settleTimer = setTimeout(forgetGesture, CLICK_GUARD_MS);
  };

  /** Where the pointer went down, and whether it has just lifted from a drag (its click is then not a tap). */
  let downAt: { x: number; y: number } | null = null;
  let dragEnded = false;
  let dragTimer: ReturnType<typeof setTimeout> | undefined;

  function lifted(e: PointerEvent) {
    if (!downAt || !movedBeyondSlop(downAt, { x: e.clientX, y: e.clientY })) return;
    dragEnded = true;
    clearTimeout(dragTimer);
    dragTimer = setTimeout(() => (dragEnded = false), CLICK_GUARD_MS); // the click follows at once or not at all
  }

  function down(e: PointerEvent) {
    downAt = { x: e.clientX, y: e.clientY };
    dragEnded = false;
    forgetGesture(); // every touch, whatever it lands on, starts clean
    if (!touchLike(e)) return;
    const selected = window.getSelection()?.toString() ?? '';
    if (showsActions && startsPress(e.target, selected)) press.start(e.clientX, e.clientY);
  }

  function move(e: PointerEvent) {
    if (touchLike(e)) press.move(e.clientX, e.clientY);
  }

  function cancel() {
    press.cancel();
    if (press.fired) settle();
  }
</script>

{#snippet dismissButton()}
  <IconButton
    icon={X}
    label="Dismiss: {item.line}"
    tip="Dismiss"
    size="sm"
    variant="ghost"
    class="phone:relative phone:w-11 phone:before:absolute phone:before:inset-x-0 phone:before:-inset-y-2 phone:before:content-['']"
    onclick={dismiss}
  />
{/snippet}

<ListRow padded={false} interactive={false} class="group overflow-x-clip">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -- the row is the keyboard's stop for the item: ↵ opens it -->
  <div
    bind:this={row}
    role="group"
    aria-label={item.line}
    data-next-key={item.key}
    {@attach rowStops({
      group: 'next',
      onmenu: () => row && openMenu(row),
      walk: { scope: '[data-next-scope]' },
    })}
    onkeydown={(e) => {
      if (e.target === e.currentTarget && e.key === 'Enter' && !e.altKey && !e.metaKey && !e.ctrlKey && onopen) {
        e.preventDefault();
        onopen();
      }
    }}
    class="flex flex-col rounded-md px-2.5 py-2 phone:py-2.5"
    {oncontextmenu}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={(e) => {
      lifted(e);
      cancel();
    }}
    onpointercancel={cancel}
    onclickcapture={(e) => {
      // A drag (a sideways swipe, or a mouse pulled across the line) that lifts on the item is not a tap.
      if (dragEnded) {
        dragEnded = false;
        e.stopPropagation();
        e.preventDefault();
        return;
      }
      // The lift after a long-press is not a tap.
      if (!press.consume()) return;
      e.stopPropagation();
      e.preventDefault();
    }}
  >
    <div class="flex items-start gap-1">
    {#if onopen}
      <TextLink
        data-user-text
        data-line
        class="min-w-0 flex-1 phone:select-none phone:[-webkit-touch-callout:none] font-content leading-[1.45] [overflow-wrap:anywhere] phone:relative phone:before:absolute phone:before:inset-x-0 phone:before:-inset-y-3 phone:before:content-[''] {handled ? 'opacity-60' : ''}"
        onclick={onopen}
      >
        {item.line}
      </TextLink>
    {:else}
      <p
        data-user-text
        class="min-w-0 flex-1 phone:select-none phone:[-webkit-touch-callout:none] font-content leading-[1.45] [overflow-wrap:anywhere] {handled ? 'text-faint' : 'text-ink'}"
      >
        {item.line}
      </p>
    {/if}
    {#if dismiss && !showsActions && !handled}
      <span
        class="shrink-0 transition-opacity duration-(--dur) ease-out {viewport.isPhone
          ? ''
          : 'opacity-0 group-focus-within:opacity-100 desktop:group-hover:opacity-100'}"
      >
        {@render dismissButton()}
      </span>
    {/if}
    </div>
    {#if showsActions && items && context}
      <NextActions
        {item}
        {proposal}
        today={context.today}
        {applying}
        onproposal={() => void tapProposal()}
        actions={inRow}
        actionItems={items}
        dismiss={dismissButton}
      />
    {/if}
    {#if handled && context}
      <p class="relative mt-1 flex min-h-7 flex-wrap items-center gap-x-1.5 text-xs text-muted" role="status">
        <span class="inline-flex items-center gap-1.5">
          {#if handledGlyph(handled.action) === 'circle_slash'}
            <CircleSlash class="size-4 shrink-0" />
          {:else if handledGlyph(handled.action) === 'calendar_clock'}
            <CalendarClock class="size-4 shrink-0" />
          {:else}
            <Check class="size-4 shrink-0" />
          {/if}
          {handledLine(handled)}
        </span>
        {#if handledOpens(handled)}
          <span aria-hidden="true">·</span>
          <TextLink
            data-open
            class="font-semibold underline underline-offset-2 phone:relative phone:before:absolute phone:before:-inset-2 phone:before:content-['']"
            onclick={() => openHandled(handled)}>Open</TextLink
          >
        {/if}
        <span aria-hidden="true">·</span>
        <TextLink
          data-undo
          class="font-semibold underline underline-offset-2 phone:relative phone:before:absolute phone:before:-inset-2 phone:before:content-['']"
          onclick={() => void undoHandled(item, context)}>Undo</TextLink
        >
      </p>
    {/if}
    {#if composing}
      <div data-compose>
        <NextCompose
          mode={composing.mode}
          initial={composing.initial}
          onsave={save}
          oncancel={() => {
            composing = null;
            landFocus();
          }}
        />
      </div>
    {/if}
  </div>
  {#if context}
    <ActionMenu
      bind:open={menuOpen}
      anchor={menuAnchor}
      items={menu}
      label="Actions"
      fallbackFocus={replyButton}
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
