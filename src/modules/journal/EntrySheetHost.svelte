<!--
  EntrySheetHost: the New entry sheet's gate, mounted by the shell for as long as the Journal is on
  (the Module's `overlay`). N, the top bar's "New entry" and the phone's Journal-tab long-press open
  it; the content only exists while it is open.
-->
<script lang="ts">
  import type { ModuleContext } from '../../lib/router';
  import EntrySheet from './EntrySheet.svelte';
  import { newEntry } from './new-entry.svelte';

  let { ctx }: { ctx: ModuleContext } = $props();
</script>

{#if newEntry.open}
  <EntrySheet {ctx} />
{/if}
