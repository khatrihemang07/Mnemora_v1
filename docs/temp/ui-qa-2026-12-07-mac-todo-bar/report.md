# Mac Todo bar QA, 2026-12-07 (browser only)

Setup: Brave "Agent Browser" profile, window on the built-in Color LCD (left 1920, screen.width 1366, window 1280 wide). Desktop viewport 1280x720 (also 1200x600, 1200x420, 1600x900 via CDP device-metrics override, no `html[data-phone]`); phone 390x844 mobile+touch emulation. Fresh in-memory sandbox; I created Lists Home (emoji), Work (renamed Office), Errands and a few Tasks. Input via CDP `Input.dispatchMouseEvent` (mouseWheel bursts of 10 events over 150ms; Shift = modifiers 8), key and touch events. Screenshots are the numbered PNGs in this folder.

| # | Item | Result |
|---|------|--------|
| 1a | Sidebar: no nested Todo rows (Inbox/Today/.../Lists) in the nav; Todo row keeps its badge (1 once a Task was due today) | PASS |
| 1b | Collapsed rail (cmd+\): hover and right-click on Todo icon show only the plain "Todo" tooltip, no flyout (31, 32) | PASS |
| 1c | 1200x600: all rows visible, nav has no scroller (29); still no scroller at 1200x420 | PASS |
| 2a | Bar under title: Inbox 5 / Today / Upcoming / All / Done + "Lists" button; counts on Inbox and Today (02, 12) | PASS |
| 2b | Each segment switches view and the lit segment matches (walk and keys) | PASS |
| 2c | Re-clicking the lit segment unlights it (nothing lit, view unchanged) | FAIL (FAIL 1) |
| 2d | Opening a List: button reads "Home" / "Office" with its emoji or list icon, tinted, no segment lit (05, 41) | PASS |
| 2e | Menu: "Lists" heading + sort button, rows with emoji and open count, + New list (12) | PASS |
| 2f | Sorts: Manual, A-Z, Z-A, Most open (Office 3, Home 1, Errands), Oldest first each reorder the menu; sort icon changes when not Manual (11, 12) | PASS |
| 2g | + New list creates a List (and opens it); name field focused | PASS |
| 2h | Right-click List: Rename (works), Emoji... (picker, emoji applied), Delete list... (empty List deletes at once with Undo toast; List with 3 Tasks shows confirm dialog above everything, Cancel/Esc closes it; menu closes behind it) (07, 08, 10, 15) | PASS (the confirm's "Delete list" / "Move to..." actions not exercised) |
| 2i | Manual sort: drag a List within the menu to reorder, up and down (14) | PASS |
| 2j | Dark and light theme, 1200 and 1600 widths (40-42 sets) | PASS with notes below |
| 3a | Drag Task onto Inbox: Task moves to Inbox, "Moved to the Inbox" toast (19) | PASS |
| 3b | Drag onto Today: becomes due today, Today badge and sidebar badge update (17, 18) | PASS |
| 3c | Rest on "Lists" ~500ms: menu closed at 200ms, open by 900ms; drop on Errands: Task moved, menu closed (20, 21) | PASS |
| 3d | Ring highlight on Inbox/Today/List targets and floating label ("Pay rent -> Today") (17, 21) | PASS (note: no label visible while over the menu, see obs.) |
| 3e | Esc during drag cancels, also when the menu was opened by the hover; nothing moves | PASS |
| 4a | Sidebar, horizontal burst, +deltaX = NEXT Module (Home, Journal, Todo, Activity, Settings), -deltaX previous; exactly one step per burst; stops at Home and at Settings | PASS |
| 4b | Sidebar vertical: +deltaY (scroll down) = next, -deltaY = previous; stops at both ends | PASS |
| 4c | Shift+vertical counts as horizontal (next/prev) | PASS |
| 4d | Second burst 60ms and 120ms after the first: no extra step; 450ms later: steps again; one continuous 600ms burst: one step | PASS |
| 4e | Page slides (`view-slide-next` / `view-slide-prev`) | PASS |
| 4f | Todo page horizontal burst: Inbox, Today, Upcoming, All, Done, then walks each List (Errands, Office, Home in menu order), back again; stops at both ends | PASS |
| 4g | Todo vertical wheel scrolls the list (0 to 217 and back at 1200x420), view unchanged; tiny deltaX (2-5) with big deltaY also scrolls only | PASS |
| 4h | No change over a focused text field; with a Task sheet open (over sheet and over sidebar); with the cmd+K palette open | PASS |
| 4i | With the Lists menu OPEN, a horizontal burst over the page changes the view behind it (menu stays open) | FAIL (FAIL 2); over the menu itself nothing happens |
| 4j | Home and Journal pages: horizontal burst over main does nothing | PASS |
| 5a | Sidebar clicks navigate; keys T, H, I, J, G+U/A/D/T/I all work | PASS |
| 5b | Q capture opens inline quick-add, Enter creates the Task | PASS |
| 5c | Phone 390x844: Todo shows PhoneSegments (Today/Upcoming/Inbox + hamburger), no desktop bar, no sidebar; view swipe walks Today, Upcoming, Inbox, All and back; tab flick walks Todo, Activity, Settings and back to Journal | PASS |

## FAIL 1: clicking the lit segment un-lights it
Repro: /todo, Inbox lit. Click "Inbox" (or any lit segment, e.g. Today) again.
Actual: `aria-checked` becomes false on every segment, nothing is lit; the view does not change. Reproduced on Inbox and Today. Looks like the single-select toggle group deselecting (SegmentedControl.svelte was modified in this branch).
Expected: stays lit.

## FAIL 2: wheel navigation works behind an open Lists menu
Repro: Todo on Inbox, click "Lists" (menu open, `aria-expanded=true`), put the pointer over the page content and send a horizontal wheel burst (deltaX 40, 10 events/150ms).
Actual: view goes Inbox to Today with the menu still open. Over the menu itself nothing happens. The brief says nothing should happen with the Lists menu open.

## Observations
- Layout shift: the segment bar truncates "Upcoming" to "Upcomi..." at 1280 when the Lists button holds a long name ("Errands", screenshot 06, 07, 09). Not seen at 1200/1600 with "Office". The Lists button grows with the List name and squeezes the bar.
- The "Group / Sort" toolbar is on its own row under the bar at the right in List views and on the title row in Today; the Lists button sits flush with the bar's right edge but the menu is wider (256px) than the button and extends past the button toward the window edge (right edge about 12px from the window at 1280, 06).
- Emoji picker (08) and the Sort submenu (11) open over the Lists menu and hide most of its rows; the right-click menu (07) overlaps the menu too. Right edges sit within 12px of the window edge at 1280.
- Sort submenu shows a thick accent focus ring around the whole panel (11), heavier than other menus.
- Floating drag label is not visible while the pointer is over a List in the open menu (21); ring on the row is.
- Dragging a List in the menu (14): dragged row dims, but no insertion line or ghost is shown, only the row under the pointer highlights.
- Upcoming is not a drop target (label shows the title only, no "->"), consistent with the spec (22).
- Creating a List with "+ New list" navigates into it (fine, but unmentioned); the new List shows a list icon until an emoji is set; open counts hide at 0.
- Light theme (41, 42): bar, tinted List button and menu all look consistent with tokens; no clipping at 1200 or 1600. Dark equally fine.
- Delete confirm dialog sits above the page, menu closes behind it (15).
- Only 5 Modules in this sandbox (no AI, Sync), so the walk is Home, Journal, Todo, Activity, Settings.

Vite on port 47821 killed (pgrep empty) and agent-browser closed.

# Re-QA after fixes (browser)

Setup: same as above (Brave "Agent Browser", window left 1920 on Color LCD, screen.width 1366; CDP wheel/drag). Fresh sandbox; Lists "Errands and groceries for the week" (24 Tasks), Home (1), Work. Screenshots are the `r2-*.png` files in this folder.

| # | Item | Result |
|---|------|--------|
| 1 | Re-click lit Inbox and Today keeps it lit (r2-01); Settings SegmentedControls (Theme, Text size, Density) also keep a re-clicked option lit and switching still works | PASS |
| 2a | Lists menu open: +x, -x wheel over page and over menu change nothing; closed: wheel changes view | PASS |
| 2b | Journal search with inline results and the input focused: sidebar wheel still switches Module (Journal to Todo and back) (r2-02c). CaptureBox `#` suggestions not tried | PASS |
| 3 | Long List name: no segment overflows (scrollWidth = clientWidth) at 1280 and 1200; List button truncates to "Erran..." (r2-03-longlist-1280/1200) | PASS |
| 4a | Emoji picker opens to the left of the Lists menu, covers no rows; menu right edge 26px from window edge at 1280 (r2-04d) | PASS |
| 4b | Sort submenu opens INSIDE the menu (x 1022-1216 over a menu at 988-1254) and hides the names of every List row, only icons and the left edge show (r2-04b). Right edge is 64px from the window edge | FAIL (see FAIL A) |
| 4c | Right-click List menu still overlaps the bottom rows (Work, New list) (r2-04c); not in the brief's list, noted | note |
| 4d | Focus ring: Sort submenu has a thick accent (violet) 2px ring plus halo around the WHOLE panel (r2-04b). A Task's ⋯ menu panel has no ring; only its trigger button and the row show the focus ring (r2-04e). So the submenu is the odd one out | note (FAIL B, minor) |
| 5a | Dragging a Task over a List row in the open menu: floating label "Errand task 1 -> Home" visible (z 60), row ringed (r2-05a). Label overlaps the next row's text (Work) | PASS |
| 5b | Dragging a List: dragged row dims, teal insertion line with a dot between rows plus a floating label (r2-05b) | PASS |
| 6a | All view scrolled to 882/882, drag Task onto Today, rest 2s: scrollTop stays constant (837 at 0.4s and 837 at 2.4s; the 45px move happened while the pointer crossed the list's top edge on the way up) (r2-06a) | PASS |
| 6b | Rest on Lists until menu opens, hover a List 2s: no scroll (r2-06b) | PASS |
| 6c | Near the list's bottom edge (y 678) scroll runs 300 to 882; near the top edge runs back to 0 | PASS |
| 7a | 1200x600 default text: vertical wheel over sidebar switches Module both ways | PASS |
| 7b | Text size Large (18px) + Comfortable at 1200x360: nav column overflows (277/235, Settings hidden) (r2-07b); vertical wheel scrolls it 0 to 42 and back without changing Module (r2-07c); horizontal wheel switches Module (Activity to Todo and back) | PASS |
| 7c | Restored Medium + Comfortable + Save (root font 16px) | done |
| 8 | Keyboard: Tab to Lists, Enter opens the menu and focus lands on the Sort button; Tab reaches each List, then "New list" (r2-08*); Enter on a List opens it, menu closes, focus back on the Lists button; Esc closes the menu and returns focus to the Lists button. Notes: sometimes the first Esc only dismisses the Sort tooltip and the menu needs a second Esc (observed once, in other runs one Esc was enough); ArrowDown inside the menu does NOT move between rows, it moves focus to the Task rows behind the menu (see FAIL C) | PARTIAL |
| 9a | Two bursts 450ms apart (and 300ms apart, and three in a row) move two (three) views, in both directions, also straight after the slide starts | PASS |
| 9b | Task with a long unbroken title (r2-09): wheel works over the row and over the page, no horizontal overflow (scrollWidth 1280 = innerWidth) | PASS |
| 10 | Regression: 2a-2i (bar, segments, List open, menu, five sorts reorder, New list, right-click Rename/Emoji/Delete, emoji applied (r2-10-2h-*), drag-reorder up and down) PASS; 3a (Moved to the Inbox, Inbox 6 to 7), 3b (Today 1) (r2-10-3b), 3c (menu closed at 200ms, open at 1000ms, drop on List "Tasks moved" toast), 3d (ring + label), 3e (Esc cancels, nothing moves) PASS; 4a-4h (both ends, +y/-y, shift, burst gating, slide class, Todo walk Inbox..Done, Errands, Home, Work and back, vertical scroll with tiny dx, no change over focused field, with Task sheet open, with palette open) PASS; 5a keys H J T G+U/A/D/I/T and Q quick-add PASS; phone 390x844: PhoneSegments (Today/Upcoming/Inbox + hamburger), no sidebar (r2-10-phone-todo) PASS | PASS |

## FAIL A: Sort submenu covers the Lists menu
Repro: 1280 wide, Todo, Lists, click the sort (...) button. The "Sort Lists by" panel opens over the menu's rows (r2-04b); List names are hidden while it is open. The Emoji picker was fixed; the Sort submenu was not (it should open to the left like the picker).

## FAIL B (minor): Sort submenu focus ring
The whole submenu panel shows the thick accent ring + halo when opened (focus on the panel container); the Task ⋯ menu shows none on its panel. Consider `outline-none` / focus-visible only on the panel.

## FAIL C: arrows do not navigate the Lists menu
Repro: focus Lists, Enter (focus on Sort), ArrowDown: focus jumps to the first Task row behind the menu ("Open Pay rent") with the menu still open; a second ArrowDown goes back to Sort in some orders. Tab/Shift+Tab work. Expected arrows to move between menu rows (or at least not leak to the page).

## Other UX notes
- Off-field wheel while a Task composer input is focused still changes view (focused field is only respected when the wheel is over it). The earlier PASS (over the field) holds.
- Inbox lists Tasks "No date, in a list" under its own 6 (shows 24 Errands Tasks) - looks like existing Inbox behaviour, not part of this branch's changes; flagged only.
- Settings guards navigation with an unsaved-changes dialog, so a wheel/keys to another Module with pending Settings changes just opens that dialog; wheel tests were redone after Save.
- Sandbox data left behind: List Work now has the house emoji, 24 Errand Tasks, one very long title Task. In-memory only.

Vite on port 47821 killed (pgrep empty), agent-browser closed.

# Re-QA round 3 (browser)

Setup: Brave "Agent Browser" (window left 1920, top 30, 1280x770, Color LCD, screen.width 1366), Vite on 47821, CDP for keys, wheel, drag and 1200/1600/390 metrics overrides. Fresh sandbox; Lists List1/List2/List3 (renamed TwoAlpha), Tasks Pay rent and Call mom. Screenshots `r3-*.png` (only the ones made through CDP were saved; the agent-browser CLI screenshots went elsewhere).

| # | Item | Result |
|---|------|--------|
| 1a | Sort submenu opens LEFT of the Lists popover, no overlap: 1200 sub 722-914 vs popover 918-1184; 1280 sub 792-984 vs popover 988; 1600 sub 951-1143 vs popover 1147-1413. Covers no List row; nearest window edge is the popover's own (16px at 1200, 26px at 1280). Right-side placement not reachable (no case where left lacked room) (r3-02-sort-1200/1280/1600) | PASS |
| 1b | Picking Name Z-A gives List3, List2, List1; A-Z gives List1, 2, 3; Manual, Most open and Oldest first apply without error. With 0 open Tasks everywhere, Most open and Oldest first order could not be told apart from the creation order | PASS (order of the last two unverified) |
| 2 | Right-click List: "List actions" menu at x 797-989 beside the popover (starts 993), covers no rows (r3-04). Rename works (List2 became TwoAlpha), Emoji... opens the picker, picked emoji shows on the List (r3-06, r3-07), Delete list... on an empty List deletes with "Deleted List1 / Undo" toast | PASS |
| 3 | Sort submenu opened by keyboard (Enter on Lists, Enter on the sort button): panel has outline none and no halo; the focused item ("Manual (drag)") has the 1.5px accent outline + 4px halo (r3-09). Group: menu, Task actions menu, Journal Entry actions menu: no panel ring, focused item keeps the ring and tint (r3-10, r3-11, r3-11b, r3-12) | PASS |
| 4 | Lists menu keyboard: Enter on Lists focuses the sort button; ArrowDown walks List1, List2, New list, wraps to the sort button; ArrowUp reverses with wrap; Home = sort button, End = New list; focus never reached a Task row. Enter on a List opens it (h1 List2), menu closes, focus back on the Lists button. ONE Esc closes the menu and focus returns to the Lists button (r3-14) | PASS |
| 5 | With the Lists menu open, and with the Sort submenu open, keys q h j k t i n d m e 1 Backspace x change nothing behind (path, title, Tasks, no quick-add input, no dialog). After closing: Q opens the quick-add input, ArrowDown focuses the first Task row, H goes Home | PASS |
| 6 | Tooltips: "Search tasks ⌘F" shows on hover and on keyboard focus (r3-17, r3-18) | PASS |
| 7a | Re-click the lit Today segment keeps aria-checked true | PASS |
| 7b | Drag Task onto the hovered Lists button (900ms), then onto the List1 row: Task moved, Inbox 7 to 6, menu closed (r3-20); drag onto Inbox: Inbox 6 to 7; drag onto Today: Today 2 to 3 (r3-19, r3-21) | PASS |
| 7c | Wheel: sidebar vertical down/up = next/previous Module; Todo page horizontal +x = Upcoming, -x = Today; with the Lists menu open the wheel over the page, over the menu, and over the sidebar changes nothing; closing restores nothing odd | PASS |
| 7d | 390x844 mobile+touch: PhoneSegments (Today, Upcoming, Inbox, "All, Done and Lists" button), no desktop radio bar (r3-22-phone) | PASS |

No FAILs. Notes: Space on the focused sort button activates it (expected); a Task dragged onto Inbox while it already has no List is a no-op for the List (a dated Task stays in Today), as designed.

Vite on port 47821 killed (pgrep empty), agent-browser closed.
