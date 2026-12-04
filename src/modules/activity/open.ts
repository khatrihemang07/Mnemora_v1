import type { ActivityRowView } from '../../lib/ipc/bindings';
import type { RoutePath } from '../../lib/router';

/** The page of each Module an item's Open goes to when its row names no place of its own. */
const HOME: Record<string, RoutePath> = {
  journal: '/journal',
  todo: '/todo',
  ai: '/ai',
  settings: '/settings',
};

/**
 * Where Open takes the person. A row that carries a link (`mnemora://todo?view=all&task=…`) goes
 * where the Module's own link handler says; a Journal Entry with a Page goes to that Entry on its
 * Page; any other goes to the Module's page.
 */
export function openPathOf(
  row: Pick<ActivityRowView, 'link' | 'item' | 'date'>,
  routeForLink: (link: string) => RoutePath,
): RoutePath {
  if (row.link) return routeForLink(row.link);
  if (row.item.module === 'journal' && row.item.entity === 'entry' && row.date)
    return routeForLink(
      `mnemora://journal?date=${row.date}&entry=${encodeURIComponent(row.item.id)}`,
    );
  return HOME[row.item.module] ?? '/';
}
