<!--
  EntrySheet: "New entry", a Quick add for the Journal. A centred panel (a bottom sheet on a phone)
  holding the same EntryComposer as the Journal's dock, its date chip on Today. ✓, Enter or ⌘/Ctrl+Enter
  closes it and the toast says where the Entry went ("Entry added to Today") with Open, which shows
  it in the Journal. Esc or a click outside also saves and closes, without the toast; empty text
  adds nothing. If a save fails the sheet stays open with the text and the banner. Entries added
  here carry no source tag (Activity shows none).
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy } from 'svelte';
  import type { ModuleContext } from '../../lib/router';
  import { readCore } from '../../lib/settings/core';
  import { deviceQuery, settingsQuery } from '../../lib/settings/queries';
  import { clock } from '../../lib/time/clock.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { notifyAction } from '../../lib/ui/toast';
  import { entryAddedMessage, localDateString } from './dates';
  import EntryComposer from './EntryComposer.svelte';
  import { requestReveal } from './launcher.svelte';
  import { newEntry } from './new-entry.svelte';
  import { invalidateJournal } from './queries';
  import { slashValues } from './slash-values';

  let { ctx }: { ctx: ModuleContext } = $props();

  const settings = createQuery(() => settingsQuery);
  const device = createQuery(() => deviceQuery);
  const core = $derived(readCore(settings.data?.values));
  // Subscribed here, not in an effect, so `clock.now` is fresh before `today` is first read.
  onDestroy(clock.subscribe());
  const today = $derived(localDateString(clock.now));

  let composer = $state<ReturnType<typeof EntryComposer> | null>(null);
  let date = $state<string | null>(null);
  let dateOpen = $state(false);
  /** Esc and a click outside save without the toast. */
  let quiet = false;
  let closing = false;

  async function finished(id: string | null, on: string) {
    newEntry.close();
    await invalidateJournal();
    if (id && !quiet) {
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
    quiet = true;
    await composer?.finish(false);
    quiet = false;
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
    spellcheck={device.data?.spellcheck ?? true}
    slashValues={() => slashValues(new Date(), core.dateFormat, core.timeFormat)}
    autofocus
    refocus={false}
    onescape={() => void dismiss()}
    onfinished={finished}
  />
</Sheet>
