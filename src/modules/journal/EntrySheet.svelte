<!--
  EntrySheet: "New entry", a Quick add for the Journal. A centred panel (a bottom sheet on a phone)
  holding the same EntryComposer as the Journal's dock, its date chip on Today. ✓, Enter or ⌘/Ctrl+Enter
  closes it and the toast says where the Entry went ("Entry added to Today") with Open, which shows
  it in the Journal. Esc or a click outside also saves and closes with the same toast; empty text
  adds nothing (and no toast). If a save fails the sheet stays open with the text and the banner. Entries added
  here carry no source tag (Activity shows none).
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy } from 'svelte';
  import type { ModuleContext } from '../../lib/router';
  import { readCore } from '../../lib/settings/core';
  import { settingsQuery } from '../../lib/settings/queries';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import { clock } from '../../lib/time/clock.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { notifyAction } from '../../lib/ui/toast';
  import { entryAddedMessage, localDateString } from './dates';
  import EntryComposer from './EntryComposer.svelte';
  import { requestReveal } from './launcher.svelte';
  import { newEntry } from './new-entry.svelte';
  import { invalidateJournal } from './queries';
  import { slashValues } from '../../lib/time/slash-values';

  let { ctx }: { ctx: ModuleContext } = $props();

  const settings = createQuery(() => settingsQuery);
  const spellcheck = useSpellcheck();
  const core = $derived(readCore(settings.data?.values));
  // Subscribed here, not in an effect, so `clock.now` is fresh before `today` is first read.
  onDestroy(clock.subscribe());
  const today = $derived(localDateString(clock.now));

  let composer = $state<ReturnType<typeof EntryComposer> | null>(null);
  let date = $state<string | null>(null);
  let dateOpen = $state(false);
  let closing = false;

  async function finished(id: string | null, on: string) {
    newEntry.close();
    await invalidateJournal();
    if (id) {
      notifyAction(entryAddedMessage(on, today), 'Open', () => {
        requestReveal(on, id);
        ctx.navigate('/journal');
      });
    }
  }

  /** Esc or a click outside: saves what is written, then closes (it stays open if the save fails). */
  async function dismiss() {
    if (closing) return;
    closing = true;
    await composer?.finish(false);
    closing = false;
  }
</script>

<Sheet
  open
  centered
  title="New entry"
  autoFocus={false}
  onclose={() => void dismiss()}
  guardEscape={() => dateOpen}
>
  <EntryComposer
    bind:this={composer}
    bind:date
    bind:dateOpen
    {today}
    weekStart={core.weekStart}
    spellcheck={spellcheck.on}
    slashValues={() => slashValues(new Date(), core.dateFormat, core.timeFormat)}
    autofocus
    refocus={false}
    onescape={() => void dismiss()}
    onfinished={finished}
  />
</Sheet>
