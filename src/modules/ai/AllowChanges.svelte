<!-- AllowChanges: the switch that lets the AI create, change and delete Tasks and Entries. A synced
     setting (`ai.allow_changes`, on unless turned off); changes save at once. -->
<script lang="ts">
  import { createQuery, useQueryClient } from '@tanstack/svelte-query';
  import { commands } from '../../lib/ipc/bindings';
  import { unwrap } from '../../lib/ipc/unwrap';
  import { settingsQuery } from '../../lib/settings/queries';
  import SettingRow from '../../lib/ui/SettingRow.svelte';
  import SettingSection from '../../lib/ui/SettingSection.svelte';
  import Switch from '../../lib/ui/Switch.svelte';
  import { notifyError } from '../../lib/ui/toast';
  import { ALLOW_CHANGES_KEY, allowsChanges } from './allow-changes';

  const client = useQueryClient();
  const settings = createQuery(() => settingsQuery);
  const on = $derived(allowsChanges(settings.data?.values));

  async function set(value: boolean) {
    try {
      await unwrap(commands.settingsSave([{ key: ALLOW_CHANGES_KEY, value }]));
      await client.invalidateQueries({ queryKey: settingsQuery.queryKey });
    } catch (failure) {
      notifyError(failure instanceof Error ? failure.message : 'Could not save the setting.');
    }
  }
</script>

<SettingSection title="Changes">
  <SettingRow
    label="Let the AI change Journal and Tasks"
    hint="When on, the AI can create, change and delete Tasks and Entries when you ask it to. Every change can be undone in Activity."
  >
    <Switch checked={on} label="Let the AI change Journal and Tasks" onchange={(v) => void set(v)} />
  </SettingRow>
</SettingSection>
