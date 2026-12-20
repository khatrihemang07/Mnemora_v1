<!-- Shortcuts: read-only reference, grouped. -->
<script lang="ts">
  import Kbd from '../../../lib/ui/Kbd.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import SettingSection from '../../../lib/ui/SettingSection.svelte';
  import { SHORTCUT_GROUPS } from '../../../shell/shortcuts';
</script>

{#each SHORTCUT_GROUPS as group (group.title)}
  <SettingSection title={group.title}>
    {#each group.rows as s (s.label)}
      <SettingRow label={s.label}><Kbd keys={s.keys} /></SettingRow>
    {/each}
  </SettingSection>
{/each}
