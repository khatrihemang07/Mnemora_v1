/**
 * Which way the last route change was swiped (the phone tab bar), so the new page slides in from
 * that side instead of fading; null for any other navigation.
 */
class RouteSlide {
  dir = $state<'next' | 'prev' | null>(null);
}

export const routeSlide = new RouteSlide();
