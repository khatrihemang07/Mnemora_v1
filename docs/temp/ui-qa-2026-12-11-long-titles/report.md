# QA report: long task titles (feat/long-task-titles) 2026-12-11

Environment: browser mock via `pnpm dev` (Brave "Agent Browser", moved onto Color LCD; desktop 1260x719, phone layout 500x722 because Brave's minimum window width is ~500, not 390x844); real phone 10BD8H0UM50004X, debug Sandbox APK built with `make android-sandbox` (1080x2400). Mac Sandbox app not used. vite and gradle stopped.

| ID | Result | Evidence |
|---|---|---|
| A rows 4-line clamp + "…" (desktop, phone width, real phone), short titles unaffected | PASS | d04-row-clamp.png, p01-inbox.png, a10.png |
| A strike-through on Done rows | NOT CHECKED | |
| A search results / List rows | NOT CHECKED | only Inbox, Today, Done lists seen |
| B wrap, no sideways scroll (+New task row, Q, quick edit E, sheet title) | PASS | d01, d02, d10, p11, a03 |
| B highlights align on line 2+ | PASS | d01-new-120.png, p11-quickadd-wrap.png |
| B Enter never inserts a break (new row, sheet, phone IME Enter) | PASS | a07 (Enter ignored over 500), a09 (added) |
| B paste with line breaks -> spaces | PASS in quick edit ("line one line two line three"). In New task / Q a multi-line paste puts line 1 in the title and the rest in notes (existing design, not spaces) | |
| C typing continues past 500, red "Title limit: N / 500", live count | PASS | d02, d07, p07, a07 |
| C Enter / Add / Save disabled over; 500 ok, 501 disabled; nothing >500 saved | PASS | d02 (Enter no-op, Add disabled), p07 |
| D new-task boxes: Esc, click outside open Add/Discard/Keep editing; stays open; Keep returns with text; Save disabled over | PASS | d03, p12, a05 |
| D Android back (new-task sheet): 1st back hides keyboard, 2nd asks | PASS | a04, a05 |
| D Mac sheet title: Esc, x, scrim click ask when changed; Save disabled over; Discard after scrim click leaves sheet open | PASS | d09 |
| D phone Edit view: Back / Esc / Android back ask when changed; no changes -> leaves silently | PASS | p08, b04 |
| D scrim tap while editing on the real phone | NOT CHECKED | |
| E sheet opens at part height: 62.0% (browser: top 274/722, height 447.6) ; phone ~62.1% (top 758/2000 on screenshot) | PASS | p02, a11 |
| E drag up -> full (100% of viewport, under status bar on phone) | PASS | p03-full.png, a12.png |
| E drag down from full (content top) -> part 62% | PASS (needs >= ~137px or a flick, otherwise snaps back to full) | p04 |
| E drag down from part -> closes; scrim tap closes | PASS | a15.png |
| E small drags settle at 62%, no collapse | PASS (4 small drags, height always 62.0%) | |
| E keyboard pushes sheet | PASS (new-task sheet, edit view) | a03, b01 |
| F Edit task view layout, Save greyed until changed, chips/comments/history hidden | PASS | p06, b01 |
| F long title: box stops above keyboard, scrolls inside, caret visible, Notes visible | PASS on real phone | b01.png, b02.png |
| F pull on sheet does not drop it to part; pull inside box scrolls the text only | PASS | b03.png |
| F Save returns to normal sheet (62%) | PASS | b06, p09 |
| F over 500: banner + Save disabled; back asks; Save disabled in dialog | PASS | b02, b04 |
| G Mac sheet shows full title, click gives bordered wrapping box with Cancel/Save, Save disabled unchanged/over | PASS | d05, d06, d07 |
| G Enter saves; Esc unchanged just leaves edit; Esc/x/scrim when changed ask | PASS | |
| G last line hidden in the Mac title box | FAIL, see Bug 1 | d07, d08 |
| H Settings unsaved dialog (Cancel/Discard/Save) | PASS | p14 |
| H Lists sheet opens/closes (phone) | PASS | p13 |
| H New entry sheet N | NOT CHECKED (no button in phone-width Todo) | |
| H Journal composer wraps normally, no title limit | PASS | p15 |

## Bugs

1. (Medium) Mac/desktop Task sheet, title edit box clips its last line. Steps: desktop width, open a task whose title is ~500 chars (12 wrapped lines at 1260 width), click the title. Expected: box grows to show all text, or scrolls with the caret visible. Actual: textarea height stays 268px (11 lines) while scrollHeight is 292, overflow-y is hidden, so line 12 is invisible and cannot be scrolled to; typing at the end shows nothing and the caret is off-screen (d07-sheet-over.png, d08-sheet-clip.png). Seen already on first edit of the saved 499-char title. Suspect `fit()` in `src/lib/ui/AutoTextarea.svelte` measuring with height:auto (scrollHeight 268) but the field renders taller when fixed at that height (overlay/width difference). Not seen in the phone Edit view or quick add.
2. (Low) After leaving title edit (Esc/Save), focus returns to the round checkbox (visible focus ring in p09 and b06). A further Enter/Space then completes the task. I did this by accident in the browser: Esc then Backspace/Enter marked the task Done.
3. (Low, observation) The grip bar on the phone sheet: touch drag from the grip works on the real phone (a12). In the browser touch emulation, starting on the grip hit the title button area and did nothing; likely emulation only.

## UX observations

- A 500-char title fills the whole part-height (62%) sheet on a phone: chips and Notes are below the fold until you pull up. Acceptable per spec, but the sheet could cap the title preview at part height.
- Pulling the sheet down from full needs about 137px (or a flick); shorter drags snap back with no feedback. Title area is a button, so a long title leaves little draggable area at full height.
- Checkbox in a multi-line new-task box is vertically centred (d02), while in the sheet and rows it is top-aligned; top-align for consistency.
- Banner "Title limit: N / 500" is well placed under the text, legible in dark theme. Settings dialog uses a straight apostrophe ("haven't") while the task dialogs use curly ("hasn’t").
- First Android back hides the keyboard and only the second opens the dialog; fine, but note for users.
- Scrim click + Discard in the Mac sheet keeps the sheet open (only edit discarded); some may expect it to close.

---

# Round 2 (branch at 7e46ef8)

Browser pass first (desktop 1260 wide), then `make android-sandbox` rebuilt and reinstalled on the phone. vite and gradle stopped.

| # | Check | Result | Evidence / notes |
|---|---|---|---|
| 1 | Mac sheet title box, 497 chars: all lines visible | FAIL (still clipped) | r2-05-sheet-edit-full.png: the box fits and 12 lines show, but only at one width (box 268px, last line cut off by ~0 px in that shot). After typing to 511, r2-06-sheet-over.png: height stays 268px, scrollHeight 292, overflow hidden, so the last line is cut off, hidden behind the "Title limit" line. See Bug R2-1 |
| 1b | Same right after fresh page load (font timing) | PARTIAL | Fresh load was exercised for the first edit (r2-05), which fit. The clip appears once text is added and the scrollbar gutter/width changes |
| 2 | Focus returns to the title after Save/Cancel/Discard, Enter does not complete the task | PASS desktop and phone | Desktop: after Discard, Esc and Save, activeElement is the title (`aria-label="Title: …"`); Enter re-opens editing and the task is not completed. Phone: r2-a04 (after Discard, title focus ring), r2-a05, r2-a06 (focus ring on title after Save), Enter reopens Edit view, not Done |
| 3 | Desktop scrim click while editing: Discard closes sheet, Save saves and closes, Keep editing stays open and still editing | PASS | r2-07, r2-10; Keep editing keeps text ("Short task zero X2"), Discard closes sheet with no change, Save closes and the row shows the saved title |
| 4 | Multi-line New task / Q: checkbox top-aligned with first line | PASS desktop and phone | Desktop r2-03-newtask-checkbox.png (checkbox top 572 vs textarea 572.5). Phone r2-a01-checkbox.png (WebView `lh` works, checkbox level with line 1) |
| 5 | Dialog copy "haven't" / "hasn't" | PASS | Straight apostrophes in task dialogs: r2-04-addguard.png, r2-07, r2-a02-dialog.png. I did not re-open the Settings dialog this round; Settings still uses a straight apostrophe per round 1 |
| 6 | Done rows: strike-through plus 4-line clamp | PASS | r2-11-done.png |
| 7 | Search results and List page clamp at 4 lines | PASS | r2-12-listpage.png, r2-13-search.png (open and done rows) |
| 8 | New entry (N) sheet on phone | NOT CHECKED | no "New entry" control reachable on the phone Todo screen; the Lists sheet was checked in round 1 |
| 9 | Phone: scrim tap while editing the title | NOT REACHABLE | Editing the title always opens the full-screen Edit task view, which has no scrim. Scrim tap on the part sheet with no edit closes it (r2-a10-scrimclose.png). Leave guard on Back in Edit view re-verified (r2-a02 style dialog, text intact, Discard returns to the sheet) |
| 10 | Phone sweep of E and F | PASS | E: part at 62% (r2-a04-after-discard.png top 758/2000), full on drag up, back to part (r2-a09), scrim tap closes (r2-a10). F: Edit task view with keyboard, caret visible, Save returns to sheet (r2-a03, r2-a06) |

## New findings

- **R2-1 (Medium, the round 1 bug is only partly fixed):** Mac sheet title edit box still clips its last line once the text passes the point where the box is at its maximum. Steps: desktop width 1260, open a ~500-char task, click the title, press Ctrl+End and type ~14 more characters. Expected: the box grows or scrolls so the caret and last line stay visible. Actual: textarea.style.height is 268px, scrollHeight 292, overflow hidden. Measured: with height auto scrollHeight is 268 at client width 452, but at the fixed 268px height the width drops to 441 (a scrollbar gutter appears) and the text wraps to one more line (292). So fit() measures at the wider width, sets a height that is one line too short, and nothing refits (no resize event fires, since the box height did not change the width). Suggest measuring at the narrower width, or `scrollbar-gutter: stable` always, or refit after setting the height. Evidence: r2-06-sheet-over.png, JS measurements in the report text.
- **R2-2 (Low):** After dragging the phone sheet from full back to part, its content stays scrolled down (title off the top of the sheet, r2-a09-backtopart.png). The sheet should scroll to top when it returns to part.
- Note: after Save in the Edit view the title gets a focus ring (r2-a06); fine for accessibility, but it is a heavy box on a touch device.

---

# Round 3 (branch at 4dab2b0)

| # | Check | Result | Evidence |
|---|---|---|---|
| 1 | R2-1 desktop: ~500-char title, Ctrl+End, type to ~530 and beyond: every line visible, box grows line by line | PASS | Measured style.height vs scrollHeight after each 8-char chunk: 497 -> 268px/268, 505/513/521/529 -> 292px/292 (height always equals scrollHeight, overflow hidden, nothing clipped). r3-01-sheet-over.png (541 chars, 13 lines, last line plus "Title limit" banner and chips all visible) |
| 1b | ~300-char title grown past the point where the sheet scrolls | PASS | 300 -> 171px, 348 -> 196, 396 -> 220, 420 -> 244, 468/492 -> 268, height == scrollHeight each step, no flip; r3-02-300grow.png |
| 1c | Mirror highlight lines up | PASS | r3-01: "tomorrow" / "p1" highlight sits exactly under the text on the wrapped last line, chips shown below |
| 2 | R2-2 real phone: full, scroll content, pull back to part: title visible from top | PASS (one run) | r3-a01 / r3-a04 (full, content scrolled, title cut off at the top) then r3-a03-part-top.png (part height, "00alpha 01bravo..." visible from the top). Note: pulling down from full by hand-scripted swipes only worked when the drag was long/fast enough (about 180dp or a flick); shorter ones correctly snapped back to full |
| 2b | Save from Edit task view: back at part, title visible | PASS | r3-a13-after-save.png (sheet at part 62%, title from line 1, focus ring on title) |
| 3 | Real phone: typing in Edit task view grows the box and keeps the caret above the keyboard | PASS | r3-a11, r3-a12-edit-typing2.png (555 chars: last line "corge grault garply waldo fred" visible above the keyboard, banner "Title limit: 555 / 500", Notes visible). Deleting back under 500 re-enabled Save and Save worked |
| 4 | Settings unsaved dialog copy | PASS | "You changed some Settings but haven't saved them." (r3-03-settings-dialog.png) |

No new bugs. Observation: one test task ("Pay rent") and the 497-char task were left edited in the mock/Sandbox data; vite and gradle stopped.
