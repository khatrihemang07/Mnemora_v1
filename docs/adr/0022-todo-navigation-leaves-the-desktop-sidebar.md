# Todo's nested navigation leaves the desktop sidebar for an on-page bar

The desktop sidebar used to unfold Todo into its own tree: Inbox, Today, Upcoming, All, Done and the Lists, with a flyout on the icon rail and the fold remembered as a Device setting (`sidebar.todo_open`). The phone had no tree: it pins a segment bar under the title and puts All, Done and the Lists behind a sheet. Two designs for one set of destinations meant two mental models, a sidebar too tall to avoid scrolling, and no room to let the wheel mean anything.

Todo's destinations now live on its page on every device. On the desktop a bar under the page title holds Inbox, Today, Upcoming, All and Done as segments (with the Inbox and Today counts) and a "Lists ▾" menu that holds the Lists and their sort, reordering, creation and right-click actions, built from the same pieces as the phone's Lists sheet. The sidebar has one flat row per Module, so it fits the minimum window height without scrolling at the normal Text size. That let the wheel navigate (superseded by [ADR 0023](0023-one-swipe-between-modules.md): the wheel only scrolls now): over the sidebar a horizontal swipe always changes Module, and a vertical scroll does too while the column has nothing to scroll (at a large Text size it overflows, keeps its scrollbar so Settings stays reachable, and scrolls natively); over Todo's page a horizontal swipe walks the views (Inbox, Today, Upcoming, All, Done, then each List in the Lists sort); elsewhere nothing happens, so wide content still scrolls. One gesture gives one step, momentum included, and the phone's slide animation is reused.

## Consequences

- Dragging a Task onto a destination now targets the Inbox and Today segments, and the Lists in the "Lists ▾" menu, which opens when a Task rests on the button for half a second. Upcoming, All and Done never took a drop and still do not.
- The module manifest's `navTree`, the sidebar tree and rail flyout components, `shell/tree-fold.ts` and the `sidebar.todo_open` Device setting (and its `device_set_todo_open` command) are removed. An old device file that still holds the value is read and ignored.
- Dragging a Task shows its label and the List insertion line above the open menu (they are drawn on `<body>`), and auto-scroll only runs while the pointer is over the page itself.
- ~~The wheel accumulator is pure and unit-tested; the shell and Todo only choose which area a gesture belongs to.~~ Superseded by [ADR 0023](0023-one-swipe-between-modules.md): the wheel accumulator is removed.
- A Module that wants nested navigation again must put it on its own page, or reopen this decision.

## Considered Options

- **Keep the tree on the Mac and the segments on the phone**: rejected; two designs to maintain for the same destinations, and the tall sidebar is what blocks scroll-to-switch.
- **Keep the tree but make it fold shorter**: rejected; it still scrolls on small windows and keeps the rail flyout and fold state.
