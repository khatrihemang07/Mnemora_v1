/** ⌘S (Ctrl+S off the Mac): saves the Settings draft while the Save bar is up. Pure, so each rule is a Vitest case. */

export interface SaveKeyEvent {
  key: string;
  code: string;
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  isComposing?: boolean;
  defaultPrevented?: boolean;
}

/** Whether `e` is the save chord for this platform and the Settings have unsaved changes and are not saving already. */
export function isSaveKey(
  e: SaveKeyEvent,
  scene: { mac: boolean; dirty: boolean; saving: boolean },
): boolean {
  if (!scene.dirty || scene.saving || e.isComposing || e.defaultPrevented) return false;
  const mod = scene.mac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey;
  return mod && !e.altKey && !e.shiftKey && e.code === 'KeyS';
}
