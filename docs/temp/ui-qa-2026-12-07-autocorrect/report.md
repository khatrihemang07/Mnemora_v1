# Autocorrect / keyboard suggestions QA, 2026-12-07
Phone 10BD8H0UM50004X, Gboard, Sandbox app only (debug APK built with `make android-sandbox`). Browser mock via `pnpm dev --port 47821` in the Brave "Agent Browser" profile (window on the built-in display, x >= 1920).
inputType values are from `dumpsys input_method` (currentEditorInfo). NO_SUGGESTIONS 0x80000, AUTO_CORRECT 0x8000, CAP_SENTENCES 0x4000.

| Case | inputType before -> after | Result |
|---|---|---|
| Journal composer / entry editor (WebView CM) | 0x240a1 -> 0x2c0a1 (AUTO_CORRECT added) | PASS flag; double-space gives ". " (new-31); auto-pair "(" gives "()" (new-32) |
| Task notes (CM) | not captured -> 0x2c0a1 | PASS (new-14) |
| Todo + New task title (CaptureBox) | 0x8c0a1 -> 0xc0a1 (NO_SUGGESTIONS removed) | PASS; strip shows words; tmr/p1 chips + highlight line up; "#" list picker works (new-08..10) |
| Task sheet title | -> 0xc0a1 | PASS (new-15) |
| Todo search | -> 0x80a1 (no CAP, no NO_SUGGESTIONS) | PASS (new-12) |
| Journal search | -> 0x80a1 | PASS (new-19) |
| Activity search | -> 0x80a1 | PASS (new-22) |
| Widget Quick add title (native) | old code had NO_SUGGESTIONS -> 0xc001 | PASS; strip shows recieve/recieved/receive, tapping "receive" applies it (widget-02/03); tmr/p1 highlight and chips fine (widget-04) |
| Widget Quick add notes | -> 0x2c001 | PASS (widget-05) |
| List name (unchanged) | 0x8c0a1 -> 0x8c0a1 | PASS, unchanged |
| When picker typed box (unchanged) | 0x8c0a1 -> 0x8c0a1 | PASS, unchanged |
| Emoji search on phone | - | NOT TESTED on phone (picker only reachable via list header; skipped to avoid editing lists). Browser mock checked instead. |
| Gboard actually auto-CORRECTS a misspelling ("teh ", "recieve ") | - | NOT VERIFIED. In every field, including the native widget EditText, Gboard shows suggestions but did not replace the typed word on space. Same in the old build baseline (journal "tehteh" stayed). Likely Gboard's own Auto-correction setting / injected taps; I may not open keyboard settings. Flags are correct, so treat as BLOCKED. |
| Settings > General Spellcheck row, hint text | - | PASS phone (new-24) and desktop/narrow (web-09, web-12), same style as other rows |
| Journal settings no longer has Spellcheck | - | PASS (web-10, web-13) |
| Spellcheck off | - | PASS in browser: spellcheck="false" on Journal search + editor, capture box, Activity search; autocorrect="on" and writingsuggestions="true" stay. Phone: red underlines are unreliable in screenshots (shown for "tehteh" in baseline only, none for "teh"/"recieve" either on or off) so phone underline toggling is INCONCLUSIVE. Switch restored to ON on phone and in mock. |
| Open editor updates live when switch toggled | - | NOT TESTED (Settings is a separate route; checked after navigating only) |

## Browser DOM attributes (mock)
- Journal `.cm-content`: autocorrect=on, writingsuggestions=true, autocapitalize=sentences, spellcheck=true.
- Capture box (New task), Todo/Activity/Journal search, emoji search: autocorrect=on, spellcheck=true; search + emoji autocapitalize=off.
- List name: autocomplete=off only; When input: autocomplete=off, spellcheck=false. Unchanged.

## Notes / side effects
- Phone test drafts left Activity entries "recieve" and "tehteh" (written then deleted) in the Sandbox Journal history; the "teh" drafts were discarded.
- No layout glitches seen: sheet sits above the keyboard, suggestion strip does not overlap; New task sheet highlight aligned.
- No bugs found in the change.
