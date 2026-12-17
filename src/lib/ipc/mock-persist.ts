/**
 * The few Settings the browser mock keeps across a reload, in `localStorage`: Activity's filters and
 * its first-open explainer (which Rust keeps on this device, device.toml), the Module toggles and
 * the `ai.*` switches. Everything else in the
 * mock starts fresh on every load. Dev only.
 */
import type { JsonValue } from './bindings';

const STORAGE_KEY = 'mnemora-mock:kept-settings';

/** The Settings that survive a reload. */
export const KEPT_KEYS = [
  'core.activity_filters',
  'core.activity_explainer_seen',
  // Which Modules are on and the AI's own switches, so QA need not set them up after every reload.
  'core.disabled_modules',
  'core.enabled_optional_modules',
  'ai.allow_changes',
];

type Reader = Pick<Storage, 'getItem'>;
type Writer = Pick<Storage, 'setItem'>;

/** What was kept: only the known keys, and nothing at all when the stored text is not readable. */
export function loadKept(storage: Reader): Record<string, JsonValue> {
  try {
    const parsed: unknown = JSON.parse(storage.getItem(STORAGE_KEY) ?? '{}');
    if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return {};
    return Object.fromEntries(
      Object.entries(parsed).filter(([key]) => KEPT_KEYS.includes(key)),
    ) as Record<string, JsonValue>;
  } catch {
    return {};
  }
}

/** Keeps the known keys of `values`. A full or blocked storage is not an error in a dev mock. */
export function keep(storage: Writer, values: Record<string, JsonValue>): void {
  const kept = Object.fromEntries(KEPT_KEYS.filter((k) => k in values).map((k) => [k, values[k]]));
  try {
    storage.setItem(STORAGE_KEY, JSON.stringify(kept));
  } catch {
    // Nothing to do: the setting still holds until the reload.
  }
}
