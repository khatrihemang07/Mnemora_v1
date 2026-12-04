<!--
  TodoActions: Todo's own button at the right of every Todo page's top bar: search (⌘F; pressed
  while it is open). "New entry" and "New task" come from the shell (`moduleActions`, with Todo's
  `topBarActionOnOwnPage`); a phone has no top bar.
-->
<script lang="ts">
  import Search from '~icons/lucide/search';
  import { shortcutLabel } from '../../lib/platform';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import { todoSearch } from './search.svelte';
</script>

<IconButton
  icon={Search}
  label="Search tasks"
  shortcut={shortcutLabel('F')}
  aria-pressed={todoSearch.active}
  onclick={() => (todoSearch.active ? todoSearch.close() : todoSearch.open())}
/>
