import type { ItemRef } from '../ipc/bindings';

/** The Activity page's path: where "See it in Activity →" goes. */
export const ACTIVITY_PATH = '/activity';

/**
 * A request to open Activity showing one item only ("See it in Activity →" on an Entry's History).
 * It waits here until the Activity page shows and takes it, so a Module never imports Activity.
 */
class ActivityFocus {
  pending = $state<{ item: ItemRef; title: string } | null>(null);
}
export const activityFocus = new ActivityFocus();

/** Asks for Activity filtered to the item; the caller then navigates to `ACTIVITY_PATH`. */
export const requestActivityItem = (item: ItemRef, title: string): void => {
  activityFocus.pending = { item, title };
};
