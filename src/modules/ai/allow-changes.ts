/** The synced setting that lets the AI write to the Journal and Todo. */
export const ALLOW_CHANGES_KEY = 'ai.allow_changes';

/** On unless it was turned off. */
export const allowsChanges = (values: Record<string, unknown> | undefined): boolean =>
  values?.[ALLOW_CHANGES_KEY] !== false;
