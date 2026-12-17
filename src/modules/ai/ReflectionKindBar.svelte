<!--
  ReflectionKindBar: the Day · Week · Month control of the Reflections page. A small component of its
  own so the phone can move it to a bottom bar (a swipe changing kind) without touching the page.
-->
<script lang="ts">
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import SegmentedControl from '../../lib/ui/SegmentedControl.svelte';
  import { KIND_LABEL, KIND_ORDER } from './reflection-period';

  interface Props {
    kind: ReflectionKind;
    onchange: (kind: ReflectionKind) => void;
  }
  let { kind, onchange }: Props = $props();
</script>

<div data-no-pager class="w-full desktop:w-72">
  <SegmentedControl
    value={kind}
    label="Reflection kind"
    options={KIND_ORDER.map((value) => ({ value, label: KIND_LABEL[value] }))}
    {onchange}
  />
</div>
