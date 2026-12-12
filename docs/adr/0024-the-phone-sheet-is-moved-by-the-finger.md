# The phone Sheet is moved by the finger, not scrolled natively

A phone Sheet is a fixed-height panel that the finger translates: it slides up to its opening height, follows the finger 1:1 up to full, and past full the same drag scrolls its content inside the panel. A release settles on the nearest of closed, opening and full by where the speed projects it, and only a gesture that began at or below the opening height can close it. The decisions are pure (`sheet-drag.ts`, unit-tested); `sheet-scroller.ts` only reads touches and writes transforms. Touches that start horizontal (a chip strip) are left to the browser; the overlay is `touch-action: pan-x`, so vertical drags are ours and never cancelled.

The first phone engine was one native scroll container (a spacer, an opening marker with `scroll-snap-stop`, the sheet), which gave native momentum for free but made every rule a workaround: a "floor" that shrinks the spacer so a fling stops at the opening height, a fallback that pins to the marker, re-measures that must never write `scrollTop`. The person's screen recording of the Task sheet felt wrong (a drag that seemed to hold still, then a jump to full), and the movement could not be tuned because it belonged to the browser's snap and fling. A device test (slow and fast drags from the pill, title, crumb row and Date row) could not reproduce the freeze, so the change is a choice for control and one rule set, not a measured fault fix.

## Consequences

- Content momentum past full is ours (`decay`, friction 325 ms): it feels slightly different from Chrome's fling and it does not chain to a fling on the sheet. The compositor no longer scrolls the sheet by itself, so a long drag costs JS per touch move.
- Native vertical scroll stays only in the pinned Edit task view (`pinFull`: `touch-action: manipulation`, panel `overflow-y: auto`).
- The footer lives outside the moving panel (always at the bottom, `--sheet-drop` moves it when the sheet closes) and the content reserves its height; a host's compact-bar logic observes the panel (`data-sheet-scroll`), not the overlay.
- If a device shows the hand-off or momentum feeling wrong, the fallback is the old native scroller (git history before this change); `sheet-motion.ts` still holds the opening-height rules both used.
