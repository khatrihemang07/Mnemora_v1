<!--
  TodoBar: the desktop's view bar under the page title: Inbox, Today, Upcoming, All and Done as a
  segment bar (Inbox and Today carry their counts, Today's red while anything is Overdue), then the
  "Lists ▾" menu. Inbox and Today take a dragged Task, as do the Lists in the menu; the target under
  the pointer wears an inset Todo-hue ring. While a List is open no segment is lit. The lit segment
  slides to the view a trackpad swipe or a click picks. The phone has `ViewBar` instead.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import SegmentedControl from '../../lib/ui/SegmentedControl.svelte';
  import { drag } from './drag.svelte';
  import ListsMenu from './ListsMenu.svelte';
  import { todoNav } from './nav.svelte';
  import { listsQuery } from './queries';
  import { VIEW_ICONS } from './view-icons';
  import { activeDesktopSegment, SMART_VIEWS, type SmartViewId, smartView, viewCount } from './views';

  const sidebar = createQuery(() => listsQuery());

  /** The segments that take a dropped Task, as the sidebar rows did: Inbox and Today. */
  const takesDrop = (id: SmartViewId) => id === 'inbox' || id === 'today';

  const options = $derived(
    SMART_VIEWS.map((v) => {
      const shown = viewCount(sidebar.data, v.id);
      return {
        value: v.id,
        label: v.label,
        icon: VIEW_ICONS[v.id],
        iconClass: 'max-[999.98px]:hidden',
        count: shown.count,
        alert: shown.alert,
        attrs: takesDrop(v.id) ? { 'data-drop-nav': v.id } : undefined,
        lit: takesDrop(v.id) && drag.nav === v.id ? '--hue-todo' : null,
      };
    }),
  );
</script>

<div class="flex items-center gap-2 pb-3">
  <!-- The segments never give way (a long List name shortens inside its own button); on a narrow desktop they drop their icons so "Lists" fits. -->
  <div class="shrink-0">
  <SegmentedControl
    value={activeDesktopSegment(todoNav.view)}
    {options}
    label="Todo views"
    slide
    onchange={(id) => todoNav.go(smartView(id))}
  />
  </div>
  <ListsMenu />
</div>
