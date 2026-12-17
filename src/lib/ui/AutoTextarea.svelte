<!--
  AutoTextarea: a frameless text field that grows with its text instead of scrolling: a Task's title
  in the sheet, which may wrap but is one line of text. Bind `value`; `label` is the accessible
  name. Enter never inserts a line break (the caller handles it through `onkeydown`); with
  `multiline`, Shift+Enter does (a comment); with `enterBreaks`, Enter does too. Bind `ref` to focus it.
  `maxHeight` (px) caps the growth: past it the field scrolls inside (the caret stays in view) and
  keeps room for its scrollbar, so an overlay drawn on top lines up.
-->
<script lang="ts">
  import type { HTMLTextareaAttributes } from 'svelte/elements';
  import { enterBreaksLine, fitHeight } from './auto-textarea-enter';

  interface Props extends Omit<HTMLTextareaAttributes, 'value'> {
    value: string;
    label: string;
    ref?: HTMLTextAreaElement | null;
    /** Shift+Enter adds a line break. */
    multiline?: boolean;
    /** Enter adds a line break too (no key sends, so the caller's button does). */
    enterBreaks?: boolean;
    /** Tallest the field grows, in px; longer text scrolls inside it. */
    maxHeight?: number | null;
  }
  let {
    value = $bindable(),
    label,
    ref = $bindable(null),
    multiline = false,
    enterBreaks = false,
    maxHeight = null,
    class: cls = '',
    onkeydown,
    ...rest
  }: Props = $props();

  function fit(el: HTMLTextAreaElement) {
    // Hold the wrapper's height while measuring: collapsing the field to `auto` would otherwise
    // shrink a scrolling ancestor (the Task sheet), hide its scrollbar and widen the field, so the
    // text would be measured at a width it does not have and come out a line short.
    const holder = el.parentElement;
    const held = holder?.style.minHeight ?? '';
    if (holder) holder.style.minHeight = `${holder.offsetHeight}px`;
    el.style.height = 'auto';
    // scrollHeight leaves out the border; the box is border-box, so it must be added back.
    const border = el.offsetHeight - el.clientHeight;
    const size = fitHeight(el.scrollHeight + Math.max(0, border), maxHeight);
    el.style.height = `${size.height}px`;
    el.style.overflowY = size.scrolls ? 'auto' : 'hidden';
    if (holder) holder.style.minHeight = held;
  }

  // Fit again when the text changes or the width does (the window or the sheet resized).
  $effect(() => {
    void value;
    void maxHeight;
    if (ref) fit(ref);
  });
  $effect(() => {
    const el = ref;
    if (!el) return;
    const refit = () => fit(el);
    // Fitting changes the field's height, which the observer would report again in the same frame
    // ("ResizeObserver loop completed with undelivered notifications"): only a change of width
    // matters here, and the refit waits for the next frame.
    let width = el.offsetWidth;
    let frame = 0;
    const watch = new ResizeObserver(() => {
      if (el.offsetWidth === width) return;
      width = el.offsetWidth;
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(refit);
    });
    watch.observe(el);
    // The field's own size does not change when a font arrives and the lines wrap differently.
    void document.fonts?.ready.then(refit);
    document.fonts?.addEventListener('loadingdone', refit);
    return () => {
      cancelAnimationFrame(frame);
      watch.disconnect();
      document.fonts?.removeEventListener('loadingdone', refit);
    };
  });
</script>

<textarea
  bind:this={ref}
  bind:value
  rows="1"
  aria-label={label}
  class="selectable block w-full resize-none overflow-hidden {maxHeight === null ? '' : '[scrollbar-gutter:stable]'} bg-transparent text-ink outline-none placeholder:text-muted {cls}"
  onkeydown={(e) => {
    if (e.key === 'Enter' && !enterBreaksLine({ shiftKey: e.shiftKey, multiline, enterBreaks })) {
      e.preventDefault();
    }
    onkeydown?.(e);
  }}
  {...rest}
></textarea>
