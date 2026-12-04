<!--
  Input: single-line text field. Bind `value`. `label` is the accessible name. `bare` drops the frame
  (border, fill, height, focus ring) for a field inside a frame that shows focus itself. Bind `ref` to
  focus it. `ownClear` hides the browser's own clear (×) on a `type="search"` field whose page draws
  its own, so there is never a pair (Activity's search); any other search field keeps the browser's.
-->
<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  interface Props extends Omit<HTMLInputAttributes, 'value'> {
    value: string;
    label: string;
    invalid?: boolean;
    bare?: boolean;
    ownClear?: boolean;
    ref?: HTMLInputElement | null;
  }
  let { value = $bindable(), label, invalid = false, bare = false, ownClear = false, ref = $bindable(null), class: cls = '', ...rest }: Props = $props();
</script>

<input
  bind:this={ref}
  bind:value
  aria-label={label}
  aria-invalid={invalid}
  data-bare={bare ? '' : undefined}
  class="selectable w-full text-ink placeholder:text-faint {ownClear ? '[&::-webkit-search-cancel-button]:hidden [&::-webkit-search-cancel-button]:appearance-none' : ''} {bare
    ? 'bg-transparent'
    : `h-(--row) min-h-8 rounded-sm border bg-surface px-3 transition-colors duration-(--dur) ease-out ${invalid ? 'border-danger' : 'border-line focus:border-accent'}`} {cls}"
  {...rest}
/>
