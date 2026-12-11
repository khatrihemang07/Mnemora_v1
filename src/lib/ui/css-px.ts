/** A CSS length (`calc(100dvh - env(safe-area-inset-top))`) in px, measured on a throwaway element. */
export function cssPx(expr: string, within: HTMLElement = document.body): number {
  const probe = document.createElement('div');
  probe.setAttribute('aria-hidden', 'true');
  probe.style.cssText = `position:fixed;visibility:hidden;pointer-events:none;width:0;height:${expr}`;
  within.appendChild(probe);
  const px = probe.offsetHeight;
  probe.remove();
  return px;
}
