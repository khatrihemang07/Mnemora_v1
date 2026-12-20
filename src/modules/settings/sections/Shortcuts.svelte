<!-- Shortcuts: read-only reference, grouped. -->
<script lang="ts">
  import Kbd from '../../../lib/ui/Kbd.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import SettingSection from '../../../lib/ui/SettingSection.svelte';
  import { useEnabledModules } from '../../../shell/enabled.svelte';
  import { SHORTCUT_GROUPS, shortcutGroupsFor } from '../../../shell/shortcuts';

  const enabled = useEnabledModules();
  const groups = $derived(
    shortcutGroupsFor(
      SHORTCUT_GROUPS,
      enabled.list.map((m) => m.id),
    ),
  );
</script>

{#each groups as group (group.title)}
  <SettingSection title={group.title}>
    {#each group.rows as s (s.label)}
      <SettingRow label={s.label}><Kbd keys={s.keys} /></SettingRow>
    {/each}
  </SettingSection>
{/each}
