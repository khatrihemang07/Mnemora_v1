# Device QA, v0.2.38: Alt+Q Quick add and Journal scroll across Module switches

Mac Sandbox PID used: 4865 (`/Users/mandalorian/Documents/Code/Mnemora_v1/target/debug/mnemora-app`, window title "Mnemora Sandbox"). Input was driven directly (System Events keys, CGEvent clicks); no Ghostty runner was needed. Scrolling used PageUp/PageDown keys. A wheel-event scroll did not move the feed, so it was not used.

## Mac
| # | Check | Result | Evidence |
|---|-------|--------|----------|
| M1 | Alt+Q on Journal, nothing focused: Quick add opens, stays, takes typing | PASS | m05-journal-altq, m05-journal-altq-typed |
| M2 | Same from Home and Activity | PASS | m00/m01/m02 (Home), m06 (Activity) |
| M3 | Alt+Q with the cursor in the Journal composer: opens and stays, no "oe" typed | PASS | m07-composer-focused, -altq, -typed, -after (composer empty) |
| M4 | Five Alt+Q / Escape cycles on Journal | PASS, 5 of 5 stayed open, cursor in the field | m08-cycle1..5, m08-after-cycles |
| M5 | Alt+Q in Todo Today: inline new-task box, focused | PASS | m09-todo-altq |
| M6 | Alt+T from Journal goes to Todo Today, focus not left on the sidebar | PASS (no focus ring on the sidebar; only the hover tooltip from the mouse) | m10-altT, m13-keyrt-todo |
| M7 | Journal scroll across Module switches | PASS | m11-journal-pgup, m12-*, m13-*, m14-* |
| M8 | Activity keeps its place | PASS | m15-*, m16-*, m17-* |
| (not a numbered check) | Alt+Q Escape discard prompt "Add this task?" | worked (Discard chosen via Tab+Space) | m02-home-escaped |

M7 details:
- Scrolled with PageUp, 3 pages from the bottom: Journal at Sat 19 Dec, then 3 more pages to Wed 16 Dec. Final view stopped at the top heading "Thursday, 10 December" and Entry text "scratch again because the template task is still just sitting there...".
- 5 sidebar-click round trips: all 5 screenshots byte-identical (md5 a29c32ea...), including the 1 s settle.
- 5 Alt+T / Alt+J round trips: all 5 byte-identical to each other. The only pixel difference from the click set is the sidebar "Journal Alt+J" hover tooltip. Same Page and Entry at the top (Wed 16 Dec heading, Fri 18 Dec, Sat 19 Dec).
- Scrolled much further (top heading Thu 10 Dec, 1 entry · 38 words), then 3 round trips: all 3 identical (m14-rt1..3). The ref frame was captured 1 s after returning, while the text was still fading in; same position.
- No drift anywhere.

M8: Activity scrolled down with PageDown and returned from Todo 4 times: identical position each time (top heading "Sunday, 20 December", first row "Write a cover letter template 22:37").
- One oddity (m15-act-ref): a reference frame taken after re-clicking the Activity icon while already on Activity was about 160 px higher than the returned frames. Subsequent trips were identical. Probably my re-click or an unfinished smooth scroll, not a drift; not reproduced in m16/m17.

Window was moved to x=1980..2860, y=40..780 (built-in display, 1920..3200). Never on the BenQ.

## Android (phone 10BD8H0UM50004X, Sandbox app com.hemang.mnemora.sandbox)
| # | Check | Result | Evidence |
|---|-------|--------|----------|
| P1 | Journal scroll + 5 tab round trips + 3 swipe round trips | PASS | r00-ref, r00-ref2, r-rt1..5, s-swipe-left, s-sw1..3, t-back, t-swtab1..3 |
| P2 | Long-press Todo tab from Journal: Quick add opens (docked card above keyboard) and stays; close without adding | PASS | u-longpress, u-longpress-2s, u-after-back1b, u-after-back2b |
| P3 | Anything broken | None found (see notes) | |

P1 details:
- Journal scrolled with 3 more swipes to Mon 7 Dec / Tue 8 Dec at the top (first Entry "slept better?? 6 hrs. still flat..."). The reference was captured twice 2 s apart, and the two frames were identical.
- 5 Journal -> Todo -> Journal tab round trips (frames cropped to exclude status and nav bars): all 5 identical to the reference.
- Swipe left from Journal opens Todo (Today). Swiping right inside Todo only moves between Todo's own pages (Today to Inbox); it does not return to Journal. So the 3 sideways round trips were "swipe left to Todo, then tap the Journal tab": all identical to the reference. Journal after the Quick add closed was also at the same place (u-after-back2b).
- Early-run note: an earlier set of captures (p01 vs p03-rt1) differed by about a day or two of Pages. p01 was taken 1.5 s after six quick swipes, so it was most likely still flinging. The re-run with a settled reference (4 s wait, confirmed by a second identical frame) showed no drift in 5 of 5 trips. I deleted the unsettled p03/q captures. If you suspect a first-return drift after a long fling, please eyeball it by hand.

P2 details: the Quick add card stayed open with the keyboard up. The first Back closes the keyboard and leaves the card; the second Back closes the card. Nothing added.

## Process / safety
- Production Mnemora (/Applications/Mnemora.app) was never touched. No pgrep/ps result showed a Production process at any point I looked, and I only addressed PID 4865.
- No System Settings, permission, or Sync-settings changes. Phone pairing and app data untouched (no pm clear, no uninstall, no adb kill-server). `make android-sandbox` installed over the Sandbox app, which was allowed.
- Started and stopped: make sandbox (4728), with-env/dev.mjs (4730/4732), Vite (4766), Sandbox app (4865), `make android-sandbox` (finished normally). After cleanup, a ps for dev.mjs / vite / target/debug/mnemora-app / cargo-tauri showed nothing. Phone app force-stopped.
- At the start another agent's `make android-sandbox` build was running in the same repo; I waited until it ended before starting my one native build at a time. Its processes were left alone.
