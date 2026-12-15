# Capture backspace QA, 2026-12-07 (branch fix/capture-backspace, uncommitted)

Method: browser mock via agent-browser (Brave "Agent Browser" profile, window on the built-in display: screen width 1366, not the 1920 BenQ), Vite on :47821 (killed). Phone: Sandbox debug APK on 10BD8H0UM50004X; state read through the app WebView's devtools socket (read-only DOM dump of val / caret / highlighted marks / chips), screenshots via adb.
"Keyevent" = `input keyevent KEYCODE_DEL` (bypasses Gboard). "Gboard" = tap on the on-screen backspace key (980,2062).
Text is typed via `input text` / CDP typing, so real Gboard composing/underline behaviour while typing is NOT exercised (the key is committed text).

## Matrix
| Case | Browser desktop | Browser 390px | Phone keyevent | Phone Gboard key | Widget |
|---|---|---|---|---|---|
| 1 `Call Bob #Work` BS x5 | PASS | PASS | PASS | PASS | BLOCKED |
| 2 `#Wo` + `r` -> `#Wor` highlighted, List Work | PASS | PASS | PASS | PASS | BLOCKED |
| 3 `Buy milk tomorrow` BS x3 | PASS | PASS | PASS | PASS | BLOCKED |
| 4 BS, move caret, back to end, BS | PASS | not run | not run | PASS | BLOCKED |
| 5 `Call #Work ` (trailing space) | PASS | PASS | not run | PASS | BLOCKED |
| 6 x chip / kept-as-text (undo) chip / Enter / # dropdown | PASS with 1 FAIL (6b) | not run | partial | partial | BLOCKED |
| p1 chip, normal typing, paste | PASS | not run | typing PASS | - | BLOCKED |

## Per-press observations (identical on every surface that was run)
Case 1 (text after each press; marks = highlighted):
- typed `Call Bob #Work`: marks [#Work], List chip Work
- BS1 `Call Bob #Work`: nothing deleted, marks [], "#Work kept as text" chip, List falls back to Inbox
- BS2 `#Wor`, BS3 `#Wo`, BS4 `#W`: one char each, marks [], kept-as-text chip, no List chip
- BS5 `Call Bob #`: marks [], no chip (only the # suggestion list shows)
Case 2: after 3 BS (`#Wo`, plain) typing `r` gives `#Wor`, marks [#Wor], chip "#Wor -> Work". Same on Gboard and keyevent.
Case 3: BS1 unchanged text and plain, "tomorrow kept as text", When chip back to None/Today; BS2 `tomorro`, BS3 `tomorr` plain, no chips.
Case 4 (desktop and phone Gboard): BS1 plain; caret moved (Home/End on desktop, tap in field then KEYCODE_MOVE_END on phone) and back to end; further BS deletes one char each (`tomorro`, `tomorr`, `tomor`), the word stays plain, no flicker, no re-highlight loop. The earlier "kept as text" decision survives the caret move.
Case 5 `Call #Work ` : BS1 no deletion, plain; BS2 removes the space (`Call #Work`, plain, kept-as-text chip); BS3 `#Wor`; BS4 `#Wo`, all plain.
Gboard specifics: first BS did NOT delete a char on its own, no double deletions, no flicker. Gboard suggestion strip showed (tomorro / tomorrow / tomorrow's) but never altered text.
Other: p1 + fri: BS1 un-highlighted the last word (`fri`, kept as text) while p1 stayed highlighted; BS2 `fr`. Paste of `Line one #Work\nsecond line notes` gave title line with #Work highlighted (notes split off). Enter with `#Wo`: first Enter accepts Work (`#Work `), second Enter adds the Task, box closes (phone home) / stays per mode.

## FAIL 6b: kept-as-text chip does nothing right after a BS-created "kept as text"
Repro (browser, same on phone, real touch tap):
1. Open New task, type `Buy milk tomorrow` (highlighted).
2. Press BS once -> text unchanged, plain, chip `"tomorrow" kept as text (undo arrow)`.
3. Click/tap that chip without typing or moving the caret.
Expected: word is read again (highlighted, "tomorrow -> Tue 8 Dec"). Actual: nothing happens, word stays plain and the chip stays (screenshots bd6-bs-then-reread.png, pg6-reread.png).
Works when: the kept state came from the x chip (screenshots bd6-x.png, pg6-reread2.png), or the caret is moved first (Home then End) and then the chip is clicked.
Likely cause (code read only): `readAgain()` in CaptureBox.svelte clears the ignored key, but the delete `streak` is still active (it only ends on typing or caret move), so `carryStreak()` in the parse callback ignores the word at that start again. Fix idea: `readAgain` should also set `streak = null`.
Not checked in widget (blocked).

## BLOCKED: widget Quick add (case 8)
The Sandbox Todo widget is on the home screen (Today / SANDBOX, "+" at 683,846). I tapped "+" once, then the phone dropped off USB (`adb devices` empty, kill-server/start-server and ~4 min waiting did not bring it back), so the native QuickAddActivity cases 1-3 were not run. Needs a reconnect, then rerun.
Leftover on the phone Sandbox (could not delete after the disconnect): test Tasks created by Enter, named like `seed #Work` (and the List "Work"), `Ship #Work`, possibly `Call Bob ...`. Please delete if unwanted.

## Not run
Browser 390px and phone: cases 4 (390px, keyevent), 5 (keyevent), 6 fully, p1/paste; phone-width coverage of 1, 2, 3, 5 done.

## Housekeeping
Mock state resets on reload, so the List "Work" was recreated in each session by adding a task `seed #Work`. Vite (port 47821) killed, agent-browser closed.
Screenshots: bd1-bs1..5, bd2-typed-r, bd3-bs1..3, bd4-bs1, bd5-bs1..4, bd6-*, bd9-*, pw1-bs1..5, pw2, pw3-bs1..3, pk1-bs1..5, pg1-bs1..5, pg2-typed-r, pg3-bs1..3, pg4, pg5-bs1..4, pg6-*, ph-*.

## Re-QA after review fixes (browser)

Browser only (phone disconnected). agent-browser, Brave "Agent Browser" profile, built-in display (screen 1366x768), Vite :47821 (killed). Real key presses via agent-browser press/keyboard. Native paste and word/line deletes were sent through the page's CDP `Input.dispatchKeyEvent` with editing commands (`paste`, `deleteWordBackward`, `deleteToBeginningOfLine`), since a plain CDP key press does not trigger those; osascript keystrokes are blocked by macOS (no Accessibility permission, not changed). Screenshots: `r2-*`.

| Case | Result | Notes |
|---|---|---|
| 1 rerun earlier 1-6 (desktop + 390px) | PASS | Call Bob #Work BS x5; trailing-space; tomorrow BS x3 then retype; p1 + fri; x chip; all as in the earlier per-press observations |
| 2 BS then click "kept as text" chip (`tomorrow`, `#Work`, desktop; `tomorrow` at 390px) | PASS | Word is highlighted again, When: Tomorrow / List: Work restored (r2-c2-*) |
| 3 paste ends run: `Call #Work`, BS (plain), BS x5, paste `#Home` | PASS | Native paste: `#Home` highlighted, "New list Home", not kept as text (r2-c3-paste) |
| 3b multi-line clipboard `Work #Work\nsecond line notes` | PASS | `#Work` highlighted in the title (r2-c3-multiline) |
| 4 pick `#` suggestion after a BS run, Enter and click | PASS | Both `#Work` highlighted, List Work. Also tested picking straight after BS x3 (`#Wo` plain, no typing): Enter and click both give `#Work ` recognised (r2-c4-*) |
| 5 BS at caret 0, then BS at end of `Pay rent tomorrow` | PASS | Caret-0 BS does nothing; end BS keeps `tomorrow` as text, no `w` deleted (r2-c5) |
| 6 Option+BS then BS (`Pay rent tomorrow x`) | PASS | Word delete removes `x`; next BS removes the space; `tomorrow` still highlighted (not kept as text). A further BS deletes `w` (run continues) |
| 6b Cmd+BS | PASS | Line delete empties the field with no error. Plain `Meta+Backspace` press does nothing in CDP (no editing command), so tested via `deleteToBeginningOfLine` |
| 7 forward delete | PASS (limited) | `Delete` removes one char to the right; word stays plain from the earlier decision, next BS at end deletes one char. The run itself is not separately observable (any caret move also ends it); code path (`deleteContentForward` -> `streak = null`) read, not isolated |
| 8 typing, p1 chip, x chip, Enter adds Task (desktop 1280 and 390px) | PASS | `Buy milk #Work tomorrow p1`: x on p1 makes it plain, re-read brings it back, Enter added Task to Work, due Tomorrow (r2-c8-*) |

No FAIL. Observation (not a fail): after a BS run, a caret move and return does not bring back the word (the "ignored" decision survives), so BS then deletes one char; same as earlier case 4.
Housekeeping: Vite killed, agent-browser closed. Mock state resets on reload.
