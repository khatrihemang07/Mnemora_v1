# Mac QA: plain paste (PR #165 fixes plus the double-insert fix)

Real Mac Sandbox (`dev.mjs --sandbox --mac`), one instance, built-in "Color LCD" display only, addressed by PID, window-only captures. Production untouched. Keystroke was ⇧⌘V through System Events.

## Finding that changed the fix

The brief said to decide by the `paste` event. On macOS the shell's native paste reaches the page as a **cancelled `paste` event with no `clipboardData`** (no types, empty `text/plain`), for a plain-string clipboard and an RTF-only clipboard alike. Measured with a temporary probe: `n=1 true::` in both cases. It also fires no `beforeinput`/`input` event in the CodeMirror composer. So the event alone cannot tell a landed paste from an empty one, and a first attempt that trusted it either dropped the RTF fallback or doubled plain text (`plainoneplainone`, `betabeta`).

The fix therefore watches the focused field for the paste landing: a DOM mutation (`MutationObserver`), an `input`/`beforeinput` event (plain inputs), or a `paste` event that does carry `text/plain`. A paste that lands but leaves the text unchanged (selection identical to the clipboard) still counts as landed. The `insertText` fallback runs only when none of these happened.

## Results

| Case | Result | Evidence |
|---|---|---|
| (a) RTF-only, Journal composer (`clipboard info`: only `«class RTF »`) | `rtfonly` once (RTF's trailing newline included) | `02a-journal-rtf.jpg` |
| (a) RTF-only, Comment box | `rtfonly` once | `04a-comment-rtf.jpg` |
| (b) plain string `plainone`, Journal | once | `02b-journal-string.jpg` |
| (c) select `beta`, clipboard `beta`, Journal | `beta`, no duplicate | `02c-journal-same-word.jpg` |
| (c) same, Comment box | `beta`, no duplicate | `07-comment-same-word.jpg` |
| (d) HTML plus string clipboard (as a browser copy), Comment box | `Rich html link` plain, once | `06-comment-html.jpg` |
| (e) 8 files pasted into a Comment composer | see below | `05-*.jpg` |

(d) note: a clipboard holding only `public.html` (no string, no RTF) pastes nothing; the native paste gives the page nothing and `native_clipboard_text` has no HTML fallback. Browser copies always carry a string too, so this was not changed. Journal HTML-only shot: `02d-journal-html.jpg` (empty).

### (e) chips, and a clipping bug found

Before: with 8 chips the area is `max-h-25` (100 px), but two rows need 104 px (2 x 46 px chips + 8 px gap + 4 px padding), so at the top scroll position the second row's bottom edge was cut off (`05-chips-zoom-top-before.jpg`, `05-comment-chips-top-before.jpg`). At the end of the scroll the last row was whole (`05-chips-zoom.jpg`, `05-comment-chips-end.jpg`).

Fix: `max-h-26` (104 px) in `src/lib/ui/PendingFiles.svelte`. After: two whole rows with rounded bottoms at rest, rows scroll one at a time (`05-chips-zoom-top-after.jpg`, `05-comment-chips-top-after.jpg`). Pasting 8 files is 4 rows; I pasted in batches of one because the Maccy clipboard manager on this Mac truncates multi-file clipboards within a second; the app itself reads all file URLs.

QA side effect: one Sandbox comment with four files was posted by a mis-click and deleted again (`08-cleanup.jpg`).

## Automated

`pnpm check` clean, `pnpm test` all green (new cases in `src/lib/attachments/native.test.ts`: RTF-only fallback, identical-text selection gives no double insert, paste event with plain text skips the fallback). No Rust touched.
