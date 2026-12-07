/** The path (with its resumable query) each Module was last on, by Module id. */
export type RouteMemory = Readonly<Record<string, string>>;
/** Each Module's last scroll position, with the key of the view it belongs to. */
export type ScrollMemory = Readonly<Record<string, { key: string; top: number }>>;

/**
 * Notes where `moduleId` is now. Only the query parameters in `resumeParams` are kept: a sheet's
 * parameter (`task`, `device`, `pair`) must not bring its sheet back. Unchanged for an unowned address.
 */
export function recordRoute(
  memory: RouteMemory,
  moduleId: string | undefined,
  pathname: string,
  search: string,
  resumeParams: readonly string[] = [],
): RouteMemory {
  if (moduleId === undefined) return memory;
  const from = new URLSearchParams(search);
  const kept = new URLSearchParams();
  for (const name of resumeParams) {
    const value = from.get(name);
    if (value !== null) kept.set(name, value);
  }
  const query = kept.toString();
  return { ...memory, [moduleId]: query ? `${pathname}?${query}` : pathname };
}

/**
 * Where a swipe or a tap on `moduleId` should land: its remembered path, or its `root` when none
 * is remembered or `ok` says the remembered one is gone (a resolved Conflict, a Module switched off).
 */
export function resumePath(
  memory: RouteMemory,
  moduleId: string,
  root: string,
  ok: (pathname: string) => boolean,
): string {
  const stored = memory[moduleId];
  if (stored === undefined) return root;
  const pathname = stored.split('?')[0] ?? stored;
  return ok(pathname) ? stored : root;
}

export function recordScroll(
  memory: ScrollMemory,
  moduleId: string,
  key: string,
  top: number,
): ScrollMemory {
  return { ...memory, [moduleId]: { key, top } };
}

/** The saved position for `moduleId`, only when it was saved under `key` (the same view). */
export function scrollFor(memory: ScrollMemory, moduleId: string, key: string): number | null {
  const saved = memory[moduleId];
  return saved && saved.key === key ? saved.top : null;
}
