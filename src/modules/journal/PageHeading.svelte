<!--
  PageHeading: a Page's header in the feed (and its pinned copy): the shared DayHeading, flashing
  when the calendar just pointed at its day, with the desktop-only summary (hidden when Page
  summaries is off).
-->
<script lang="ts">
  import type { Page } from '../../lib/ipc/bindings';
  import DayHeading from '../../lib/ui/DayHeading.svelte';
  import { pageSummary } from './dates';
  import { useNav } from './navigation.svelte';

  let { page, today, summary }: { page: Page; today: string; summary: boolean } = $props();
  const nav = useNav();
</script>

<DayHeading
  date={page.date}
  {today}
  summary={summary && page.entry_count > 0 ? pageSummary(page.entry_count, page.word_count) : undefined}
  summaryDesktopOnly
  flash={nav.flashPage === page.date}
/>
