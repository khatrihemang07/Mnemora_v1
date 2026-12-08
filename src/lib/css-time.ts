/**
 * A CSS `<time>` value (`.14s`, `140ms`, `0s`) in milliseconds. A bare number counts as
 * milliseconds; anything unreadable is 0.
 */
export function cssTimeMs(value: string): number {
  const m = /^\s*(-?(?:\d+\.?\d*|\.\d+))(ms|s)?\s*$/i.exec(value);
  if (!m) return 0;
  const n = Number(m[1]);
  return m[2]?.toLowerCase() === 's' ? n * 1000 : n;
}
