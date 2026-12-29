import CalendarDays from '~icons/lucide/calendar-days';
import NotebookPen from '~icons/lucide/notebook-pen';
import PenLine from '~icons/lucide/pen-line';
import Search from '~icons/lucide/search';
import { shortcutLabel } from '../../lib/platform';
import type { ModuleContext, ModuleManifest } from '../../lib/router';
import { journalActivityKinds, journalActivityRestore } from './activity-kinds';
import { openJournalLink } from './deep-link';
import { requestGoToDate } from './launcher.svelte';
import { newEntry, openJournal } from './new-entry.svelte';
import { requestSearch } from './search.svelte';

/** N and "New journal entry": the New entry sheet in place, or the docked composer on the Journal. */
const newEntryHere = (ctx: ModuleContext) => newEntry.request(ctx.isActive('/journal'));

export const journalManifest: ModuleManifest = {
  id: 'journal',
  name: 'Journal',
  icon: NotebookPen,
  accentVar: '--hue-journal',
  routes: [{ path: '/journal', component: () => import('./JournalPage.svelte') }],
  nav: { order: 20 },
  // Activity's Open: mnemora://journal?date=...&entry=...
  openLink: openJournalLink,
  activityKinds: journalActivityKinds,
  activityRestore: journalActivityRestore,
  homeCard: () => import('./HomeCard.svelte'),
  // "New entry N" in the top bar of pages that opt in (Home, Todo, Activity): opens the New entry sheet.
  topBarAction: () => import('./NewEntryButton.svelte'),
  overlay: () => import('./EntrySheetHost.svelte'),
  // Held on the phone's Journal tab, the sheet opens from any page (the phone's N); on the Journal
  // with a comment in the box, the box takes the focus instead.
  phoneTab: { onLongPress: (ctx) => newEntry.longPress(ctx.isActive('/journal')) },
  settingsSection: {
    label: 'Journal',
    icon: NotebookPen,
    component: () => import('./JournalSettings.svelte'),
  },
  // N starts an Entry from anywhere (ADR 0011): the sheet in place, the composer on the Journal.
  // ⌥J opens the Journal, and on it the composer; ⌥N is N that also works while typing. / searches
  // the Journal while it is on screen.
  moduleKeys: [
    {
      key: 'j',
      navId: 'journal',
      goto: 'Journal (on the Journal: focus the composer)',
      run: openJournal,
    },
    { key: 'n', run: newEntryHere },
  ],
  bareKeys: [
    { key: 'n', run: newEntryHere },
    { key: '/', when: (ctx) => ctx.isActive('/journal'), run: () => requestSearch('') },
  ],
  paletteActions: [
    {
      id: 'new',
      label: 'New journal entry',
      icon: PenLine,
      shortcut: 'N',
      run: newEntryHere,
    },
    {
      id: 'search',
      label: 'Search Journal',
      icon: Search,
      shortcut: shortcutLabel('F'),
      run: (ctx) => {
        requestSearch('');
        ctx.navigate('/journal');
      },
    },
    {
      id: 'goto',
      label: 'Go to date…',
      icon: CalendarDays,
      shortcut: shortcutLabel('G'),
      run: (ctx) => {
        requestGoToDate();
        ctx.navigate('/journal');
      },
    },
    {
      // Shown once something is typed: ⌘K, "river", Enter searches the Journal for it.
      id: 'search-for',
      label: 'Search Journal for…',
      icon: Search,
      queryLabel: (query) => `Search Journal for “${query}”`,
      run: (ctx, query) => {
        requestSearch(query);
        ctx.navigate('/journal');
      },
    },
  ],
};
