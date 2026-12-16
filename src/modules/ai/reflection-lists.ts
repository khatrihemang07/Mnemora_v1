/**
 * Whether every list has its first answer. Reads each list's `isPending`: a query tracks only the
 * result fields that were read, so a short-circuit that skips a list would leave it unwatched, and
 * if it answered before it was read the page would stay on "Loading…" for good.
 */
export function listsSettled(lists: readonly { isPending: boolean }[]): boolean {
  return lists.map((list) => list.isPending).every((pending) => !pending);
}
