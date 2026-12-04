<!--
  ListRow: the one row of every list, as the Journal's Entries have it: a rounded box that reaches
  2.5 (the inset) past the column on both sides so its tint lines up with the text, a hairline above
  every row that follows another row, `bg-hover` on hover and focus and the global focus outline.
  The hairline comes from `[&+&]`: it appears between rows that are siblings, never after the last
  and never across a heading (which is not a row). A virtual list wraps each row in its own box, so
  there pass `divided` (true: a hairline above this row; false: none) instead. `active` is the
  keyboard-selected row (Todo's ring, Activity's open History): the hover tint plus the same outline
  focus shows. `padded={false}` leaves the inset padding to a child (a row that slides over a
  backdrop). `interactive={false}` drops the hover tint (a row held open). `as` picks the element;
  every other attribute (role, data-*, handlers, aria-*, class) passes through, and `ref` binds it.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';

  interface Props extends Omit<HTMLAttributes<HTMLElement>, 'children'> {
    as?: string;
    /** For `as="button"`. */
    type?: 'button' | 'submit' | 'reset';
    ref?: HTMLElement | null;
    active?: boolean;
    interactive?: boolean;
    padded?: boolean;
    divided?: boolean;
    children?: Snippet;
  }
  let {
    as = 'div',
    ref = $bindable(null),
    active = false,
    interactive = true,
    padded = true,
    divided,
    class: cls = '',
    children,
    ...rest
  }: Props = $props();

  const SIBLING_RULE =
    '[&+&]:before:absolute [&+&]:before:inset-x-2.5 [&+&]:before:top-0 [&+&]:before:h-px [&+&]:before:bg-line';
  const OWN_RULE = 'before:absolute before:inset-x-2.5 before:top-0 before:h-px before:bg-line';
</script>

<svelte:element
  this={as}
  bind:this={ref}
  {...rest}
  class="relative -mx-2.5 rounded-md transition-[opacity,background-color,box-shadow] duration-(--dur) ease-out
    {padded ? 'px-2.5 py-2' : ''} {divided === true ? OWN_RULE : SIBLING_RULE}
    {active ? 'bg-hover outline-[1.5px] outline-offset-1 outline-accent shadow-[0_0_0_4px_var(--ring)]' : interactive ? 'hover:bg-hover focus-visible:bg-hover' : ''}
    {cls}"
>
  {@render children?.()}
</svelte:element>
