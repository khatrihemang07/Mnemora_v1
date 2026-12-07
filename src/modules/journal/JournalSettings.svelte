<!--
  JournalSettings: the Journal's section in Settings. Page summaries are a
  Preference, so they go through the shared draft and its SaveBar like every other Setting.
-->
<script lang="ts">
  import { settingsDraft as d } from '../../lib/settings/store.svelte';
  import SettingRow from '../../lib/ui/SettingRow.svelte';
  import SettingSection from '../../lib/ui/SettingSection.svelte';
  import Switch from '../../lib/ui/Switch.svelte';
  import { readJournal } from './settings';

  // The draft holds unsaved edits, so the controls show what is chosen, saved or not.
  const prefs = $derived(readJournal(d.merged()));
</script>

<SettingSection title="Journal">
  <SettingRow label="Page summaries" hint="Show “3 entries · 120 words” in each Page header.">
    <Switch
      label="Page summaries"
      checked={prefs.pageSummary}
      onchange={(on) => d.set('journal.page_summary', on)}
    />
  </SettingRow>
</SettingSection>
