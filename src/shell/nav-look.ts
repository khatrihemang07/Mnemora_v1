import type { ModuleBadge } from '../lib/router';

/** A sidebar row's tooltip: where a click goes ("Go to Todo"); the Module key sits beside it. */
export const goToLabel = (name: string): string => `Go to ${name}`;

/** The colour of the plain number at the right of a sidebar row: grey, red while a Task is overdue. */
export function inlineCountTone(badge: ModuleBadge): 'plain' | 'danger' | 'sync' | 'warn' {
  if (badge.tone === 'sync') return 'sync';
  if (badge.tone === 'warn') return 'warn';
  return badge.alert ? 'danger' : 'plain';
}
