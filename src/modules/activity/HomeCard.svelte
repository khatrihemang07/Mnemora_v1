<!--
  HomeCard: Activity on Home, one sentence of what was done today ("Today so far: 2 Entries written, 5 Tasks
  done, 1 question asked."), or a gentle line when nothing was, and an Open button.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import History from '~icons/lucide/history';
  import type { HomeCardProps } from '../../lib/router';
  import Button from '../../lib/ui/Button.svelte';
  import Card from '../../lib/ui/Card.svelte';
  import { summaryQuery } from './queries';

  let { ctx }: HomeCardProps = $props();

  const summary = createQuery(() => summaryQuery());
</script>

<section data-home-activity>
  <Card>
    <div class="flex items-center gap-2.5">
      <span
        class="grid size-8 shrink-0 place-items-center rounded-full bg-[color-mix(in_oklch,var(--hue-settings)_16%,transparent)] text-hue-settings"
      >
        <History class="size-4" />
      </span>
      <div class="min-w-0 flex-1">
        <h2 class="font-content font-(weight:--display-weight) text-ink">Activity</h2>
        <p class="font-content text-sm text-muted">{summary.data?.sentence ?? ' '}</p>
      </div>
      <Button size="sm" variant="secondary" onclick={() => ctx.navigate('/activity')}>Open</Button>
    </div>
  </Card>
</section>
