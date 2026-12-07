export { blockNavigation } from 'sv-router';
export { closeOnBack, installBackButton, interceptBack } from './back-button.svelte';
export { createAppRouter } from './create';
export { dynamicActions } from './dynamic-actions.svelte';
export type {
  BareKey,
  DeviceSwitch,
  HomeCardLoader,
  HomeCardProps,
  ModuleAction,
  ModuleBadge,
  ModuleContext,
  ModuleManifest,
  OverlayProps,
  PhoneTabActions,
  RouteLoader,
  RoutePath,
  TopBarActionLoader,
  TopBarActionProps,
} from './manifest';
export { cachedPage, loadPage } from './page-cache';
export { PageSlot, providePageSlot, usePageSlot } from './page-slot.svelte';
export type { PageScrollStore } from './page-scroll';
export { default as PageView } from './PageView.svelte';
export { default as RouterRoot } from './RouterRoot.svelte';
export type { NavEntry } from './routes';
export { buildRoutes, navEntries } from './routes';
