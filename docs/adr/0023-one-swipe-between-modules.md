# One swipe moves between Modules on the phone, and the Mac wheel does nothing

On the phone, a sideways swipe anywhere on any page moves one Module along the walk the tab bar already had: the tabs in their stored order, then the More Modules, Settings last. It stops at both ends with a rubber band and does not wrap. The current page follows the finger, and the neighbour Module's real page is mounted beside it once the drag locks sideways; the page that slides in becomes the current page, with no remount. The drag commits past a third of the width or on a flick of more than about 30px, otherwise it springs back, and a light haptic tick marks a commit. A drag that starts vertically stays a native scroll. A swipe adds a Back step, as a tab tap does.

The earlier swipes were decided only on release, needed a long, flat drag and worked only on certain targets (the tab bar, Todo's title and rows, the week strip), so they often did nothing and never felt like moving a page. They are removed: Todo's views and the Upcoming weeks are tap-only, and the tab-bar flick is folded into the one swipe. The row hold menu, hold-drag and the toast swipe are unchanged.

The pager does not start near either screen edge (Android's Back gesture), while a text field has focus or the keyboard is up, while any sheet, menu or dialog is open, over content that scrolls sideways or a `data-no-pager` region, or with a second finger down. A touch during a settle catches the page: the settle finishes at once (no blink) and the new drag starts from there. A held Task row lifting aborts it. With Reduce motion on, the page still follows the finger and the settle after release is instant.

Each Module remembers its last route and scroll position for the session, and a swipe and a tab or More tap both return there. A Module lists the query parameters worth resuming (`resumeParams`; AI's `conversation`); a sheet's parameter is never kept. Tapping the active tab keeps its existing action.

The Mac has no wheel or trackpad navigation any more, over the sidebar or over Todo's page: the wheel only scrolls. The flat sidebar and Todo's bar with the Lists menu stay.

## Consequences

- The router no longer draws pages. sv-router renders stub pages (`RouterRoot`), and its `beforeLoad` fills a page cache (`page-cache.ts`); `PageView` draws the cached page inside a `PageSlot` (the page's own address, `active` flag and phone bar). This is what lets the pager hold two pages side by side, one instance each. It relies on sv-router 0.19.0 awaiting `beforeLoad` before it changes location; the version is pinned and a test covers the cache fill. If it ever stops holding, the fallback is to remount the page on commit.
- A page held beside the current one is not active: pages gate app-wide effects (the header, the + button, back guards, the AI composer's toast offset) on `slot.active`. A new page that touches such state must do the same.
- `navigate(path, { instant: true })` skips the View Transition; the pager uses it because it has already slid the page in. The `slide` option, `route-slide.svelte.ts` and the `.view-slide-*` keyframes are gone. The desktop keeps its fade and View Transition.
- The gesture maths (offset, rubber band, release velocity, commit rule, axis lock) is pure and unit-tested in `src/lib/swipe.ts`, as are the page cache and the Module memory; `PagePager` and `pager-guard` only choose when a drag may start and move the pixels.
- The moving track has no transform while idle, so `position: fixed` children keep working. `touch-action: pan-y` sits on the page slots and their vertical scrollers (`app.css`); pointer capture is not used.
- The two neighbours' pages are pre-mounted, off-screen and inert, one at a time while the browser is idle after a navigation or settle (`armed` in `PagePager`), so a drag never mounts a page: measured on a device, mounting one at the lock cost a 70-110 ms main-thread task and a dropped-frame hitch. A drag that beats the idle mount still mounts the neighbour at the lock. After a commit the page we left stays mounted as a neighbour and the page two away is unmounted at once. The neighbour in the direction of the last swipe is mounted first, only in an idle period with 20 ms to spare, 600 ms after a settle and 500 ms after a finger went down. The track keeps its pages in walk order, whoever is current: moving a mounted page's element in the DOM resets its scroll position (a keyed each reorder on promotion lost the Journal's scroll), so a neighbour keeps its place while off-screen. The track gets `will-change: transform` only while it is frozen for a drag or settle.
- The settle duration is read from `--dur` as a CSS time (`.14s`); it was once parsed as milliseconds, which made the settle about 0.3 ms, an instant jump.
- Supersedes the wheel paragraph and the "wheel accumulator" consequence of [ADR 0022](0022-todo-navigation-leaves-the-desktop-sidebar.md).

## Considered Options

- **Keep per-area swipes (title, rows, tab bar) and tune the thresholds**: rejected; the dead gestures came from deciding on release and from where a swipe could start, not from the numbers.
- **Render only the current page and slide a screenshot or a placeholder**: rejected; the neighbour should show real content while it moves.
- **Remount the neighbour on commit**: rejected as the first choice (a visible flash and lost state); kept as the fallback if the router's loading order changes.
- **Keep the Mac wheel navigation**: rejected; it was unreliable and one gesture meaning different things by area was hard to learn.
