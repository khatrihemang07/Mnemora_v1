# QA: Alt+Q Quick add and Journal scroll restore (web mock, branch fix/altq-journal-scroll)

Brave profile "Agent Browser", window on the built-in display (CDP bounds left=1920, built-in spans x 1920-3200). Viewport ~1260x702, desktop layout.

## Fix 1: Alt+Q

| # | Check | Result | Screenshot |
|---|-------|--------|-----------|
| 1 | Journal, nothing focused: Alt+Q opens "Quick add to Inbox", stays open after 1 s, textarea focused, typed text appears; Escape asks Discard, discarded | PASS | 02, 03 |
| 2 | Same on Home and Activity | PASS | 04-Home-altq, 04-Activity-altq |
| 3 | Journal composer focused: Alt+Q opens Quick add and stays; composer shows no "œ" | PASS | 05 |
| 4 | Todo Today: Alt+Q opens inline "Task name" textarea in the list, focused, no dialog; Escape closes it | PASS | 06 |
| 5 | Five open/Escape cycles in a row (0.5 s wait each), plus 3 rapid Alt+Q/Escape pairs then a 4th Alt+Q | PASS (5/5 stayed open, 4th after rapid pairs open too) | none |
| 6 | Alt+T from Journal goes to /todo (Today); focus is BODY not sidebar; ArrowDown focuses "Open Call the travel agent" in the page list | PASS | 08 |
| 7 | Plain Q on Home: Quick add opens and stays | PASS | 07 |

## Fix 2: Journal scroll across Module switches

Data: the mock Journal was not scrollable (scrollHeight 584 = clientHeight), so I added 14 four-line Entries on today via the composer (scrollHeight 2847, clientHeight 584). Older mock Pages are only 17, 18, 20 Dec; no extra Pages loaded on scroll. Scroll was set via scrollTop (a mouse-wheel scroll did nothing in this harness).

| # | Check | Result | Screenshot |
|---|-------|--------|-----------|
| 1 | Spot A: scrollTop 1100, top = "Monday, 21 December" / entry "fourth line, still entry 4", offset -32 px | recorded | 10 |
| 2-3 | 5 sidebar round trips (Todo then Journal): scrollTop 1100 and same Entry/offset every time | PASS | 11, 12 |
| 3 | 5 round trips with Alt+T then Alt+J (Alt+J goes to Journal): identical, scrollTop 1100 | PASS | - |
| 4 | Spot B: scrollTop 380, top = "Entry 'Quiet start: dinner with Ravi...'" offset -62 px; 3 sidebar + 2 keyboard round trips: scrollTop 380 every time, no drift | PASS | 13, 14 |

Caveat: all the scrolled content is on one Page (today) plus the three older seeded Pages above it, so cross-Page lazy loading of older Pages was not exercised.
