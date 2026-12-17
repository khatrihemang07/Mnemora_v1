<!--
  ReflectionParts: the strip of a Week's seven Days or a Month's Weeks, each with its mark (a filled
  dot: kept, a ring: can be made, none: quiet). Tapping one opens it. Marks come from the page's
  `aiReflectionDates` answer; while it loads the dots are left out.
-->
<script lang="ts">
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import type { Mark } from './reflection-marks';

  export interface Part {
    kind: ReflectionKind;
    start: string;
    /** The top line ("Mon") and the line under it ("14"). */
    top: string;
    bottom: string;
    mark: Mark | null;
  }
  interface Props {
    parts: Part[];
    label: string;
    onopen: (kind: ReflectionKind, start: string) => void;
  }
  let { parts, label, onopen }: Props = $props();

  const MARK_WORDS: Record<Mark, string> = {
    kept: 'Reflection kept',
    can: 'can be made',
    quiet: 'quiet',
  };
</script>

<nav aria-label={label} class="grid auto-cols-fr grid-flow-col gap-1">
  {#each parts as part (part.start)}
    <Button
      variant="ghost"
      class="h-auto! min-w-0 flex-col gap-0.5! px-1! py-1.5!"
      aria-label="{part.top} {part.bottom}{part.mark ? `, ${MARK_WORDS[part.mark]}` : ''}"
      onclick={() => onopen(part.kind, part.start)}
    >
      <span class="text-2xs font-semibold text-faint">{part.top}</span>
      <span class="text-xs tabular-nums {part.mark === 'quiet' ? 'text-faint' : 'text-ink'}"
        >{part.bottom}</span
      >
      <span
        aria-hidden="true"
        class="size-1.5 rounded-full
          {part.mark === 'kept' ? 'bg-accent' : ''}
          {part.mark === 'can' ? 'border border-accent' : ''}"
      ></span>
    </Button>
  {/each}
</nav>
