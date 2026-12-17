<!--
  FromNextChip: "From Next · Wed 16 Dec" under the first question of a Conversation that "Ask AI" on a
  Next item started. It opens that Reflection. The chip lives in the question's text (its last line is
  a link to the Reflection, see `splitFromNext`), so it needs no storage of its own and travels with
  the Conversation.
-->
<script lang="ts">
  import Sparkles from '~icons/lucide/sparkles';
  import Chip from '../../lib/ui/Chip.svelte';
  import { routeForLink } from '../../shell/deep-links';
  import { moduleContext } from '../../shell/module-context';
  import { modules } from '../../shell/registry';

  interface Props {
    chip: { label: string; link: string };
  }

  let { chip }: Props = $props();
</script>

<div>
  <Chip
    icon={Sparkles}
    chevron={false}
    aria-label="Open the Reflection: {chip.label}"
    onclick={() => moduleContext.navigate(routeForLink(chip.link, modules))}
  >
    {chip.label}
  </Chip>
</div>
