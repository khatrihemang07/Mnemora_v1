/** True when the user (or the OS) asks for no animation: scrolls and slides then go instantly. */
export const prefersReducedMotion = (): boolean =>
  document.documentElement.dataset.reduceMotion === 'true' ||
  window.matchMedia('(prefers-reduced-motion: reduce)').matches;
