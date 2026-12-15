<!--
  ActionBar: a one-line, 48px bar on the card surface (it follows the theme) that says what just happened, with one action at
  the right ("Added to “Inbox” · Show"), a 4px radius. It sits in the layout of its host, unlike a
  toast (the phone's Quick add puts it under the card, above the keyboard); the host shows, fades and
  removes it. A tap never takes focus, so the on-screen keyboard stays up.
-->
<script lang="ts">
  interface Props {
    message: string;
    action: string;
    onaction: () => void;
  }
  let { message, action, onaction }: Props = $props();

  const keepFocus = (e: Event) => e.preventDefault();
</script>

<div role="status" class="flex h-12 items-center gap-3 rounded-[4px] bg-pop pr-2 pl-4 text-base text-ink shadow-pop">
  <span class="min-w-0 flex-1 truncate">{message}</span>
  <button
    type="button"
    onpointerdown={keepFocus}
    onmousedown={keepFocus}
    onclick={onaction}
    class="min-h-10 flex-none cursor-pointer rounded-sm px-2 font-semibold text-[color-mix(in_oklab,var(--hue-todo)_65%,var(--ink))]
      transition-transform duration-(--dur) ease-out active:scale-[0.96]"
  >
    {action}
  </button>
</div>
