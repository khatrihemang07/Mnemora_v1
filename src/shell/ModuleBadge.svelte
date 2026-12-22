<!--
  ModuleBadge: a Module's count (Todo's due today plus Overdue) beside its sidebar name as a plain number (grey, red while Overdue), over its
  icon on the rail, or over its tab icon on a phone. Red when something is Overdue (Sync's: its hue, amber while paused). Renders nothing
  for a Module without a badge or with nothing to count.
-->
<script lang="ts">
  import type { ModuleManifest } from '../lib/router';
  import { inlineCountTone } from './nav-look';

  interface Props {
    manifest: ModuleManifest;
    /** `inline` follows the name; `corner` floats over the top right of the icon beside it. */
    placement: 'inline' | 'corner';
  }
  let { manifest, placement }: Props = $props();

  const INLINE_TONE = {
    plain: 'text-faint',
    danger: 'font-medium text-danger',
    sync: 'font-medium text-hue-sync',
    warn: 'font-medium text-warning-ink',
  } as const;
  // The manifest of a row never changes, so its hook is called once, as component setup.
  // svelte-ignore state_referenced_locally
  const source = manifest.useBadge?.();
  const badge = $derived(source?.badge ?? null);
  const shown = $derived(
    badge?.text ?? (badge && badge.count > 99 ? '99+' : String(badge?.count ?? '')),
  );
  const tone = $derived(
    badge?.tone === 'sync'
      ? 'bg-hue-sync text-on-hue-sync'
      : badge?.tone === 'warn'
        ? 'bg-warning text-on-warning'
        : badge?.alert
          ? 'bg-danger text-on-accent'
          : 'bg-active text-muted',
  );
</script>

{#if badge && placement === 'inline'}
  <!-- Beside the name: a plain number at the right edge, no badge; red while a Task is overdue. -->
  <span
    data-badge={badge.tone ?? (badge.alert ? 'alert' : 'plain')}
    aria-label={badge.label ?? `${badge.count} due or overdue`}
    class="shrink-0 text-2xs tabular-nums {INLINE_TONE[inlineCountTone(badge)]}"
  >
    {shown}
  </span>
{:else if badge}
  <span
    data-badge={badge.tone ?? (badge.alert ? 'alert' : 'plain')}
    aria-label={badge.label ?? `${badge.count} due or overdue`}
    class="grid h-4 min-w-4 shrink-0 place-items-center rounded-full px-1 text-2xs font-semibold tabular-nums
      {tone}
      {placement === 'corner' ? 'absolute -top-2 -right-3.5 ring-2 ring-side' : ''}"
  >
    {shown}
  </span>
{/if}
