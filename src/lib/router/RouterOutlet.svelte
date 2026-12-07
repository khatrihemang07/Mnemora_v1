<!-- RouterOutlet: renders the current route with a 120ms fade between routes (N14-B), or a slide from the swiped side after a phone tab bar swipe.
  Navigation through the router wrapper uses a View Transition; this keyframe fade is the fallback. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { Router } from 'sv-router';
  import { routeSlide } from './route-slide.svelte';
  let { pathname }: { pathname: string } = $props();

  // A slide covers exactly one navigation: once the new page has mounted with it, clear it, so a
  // tap on a tab, the More sheet or Back that follows fades as usual.
  $effect(() => {
    void pathname;
    untrack(() => {
      routeSlide.dir = null;
    });
  });
</script>

<!-- Back and Forward do not go through the router wrapper: drop a slide that was left unused. -->
<svelte:window onpopstate={() => (routeSlide.dir = null)} />

{#key pathname}
  <!-- Read once, as the new page mounts: the page leaving must not change its own animation. -->
  {@const slide = untrack(() => routeSlide.dir)}
  <div class="h-full {slide === 'next' ? 'view-slide-next' : slide === 'prev' ? 'view-slide-prev' : 'route-fade'}">
    <Router />
  </div>
{/key}
