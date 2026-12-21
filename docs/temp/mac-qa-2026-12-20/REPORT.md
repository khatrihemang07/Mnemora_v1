# Mac-app QA, attachments and plain paste (2026-12-20)

Sandbox build of branch feat/subtasks-attachments (v0.2.32, target/debug binary), driven by PID on the built-in display only. Screenshots are in this folder.

## Bugs

None found that block the feature.

Observations (low severity, not confirmed as app bugs):
1. **Console error** `ResizeObserver loop completed with undelivered notifications` (logged once as `ERROR ui: unhandled UI error` at 22:28 while the Journal composer grew). Benign browser warning, but it reaches the Rust log as ERROR. Also one `svelte derived_inert` warn. No panics.
2. **Toast Undo, first click** ("Completed Parent QA and 2 sub-tasks"): the first synthetic click did nothing, a repeat click worked. Likely automation timing (toast just appeared), not reproduced as an app bug.
3. **Finder-file paste into the CaptureBox** (quick add) pastes the file's path as text (screenshot 41). A quick-add has no attachments, so this is probably intended, but outside a composer the clipboard "file" becomes a path string.
4. In Search, a Finder file with Shift+Cmd+V: not run separately (search is a Cmd+K palette). Covered in the Journal composer and CaptureBox.

## Results

| # | Check | Result | Notes |
|---|-------|--------|-------|
| 1 | Edit menu shows "Paste and Match Style" with Shift+Cmd+V under Paste | PASS | 01-edit-menu.jpg. Cmd+Z, X, C, V, A work in the composer (22, 23). |
| 2 | Shift+Cmd+V plain paste (Journal composer, Comment box, CaptureBox) | PASS | Plain text only (20, 33, 40). Cmd+V in the Journal editor still converts to Markdown: `**BOLDWORD** ... [linkword](url)` (21). Shift+Cmd+V over a selection replaces it (30). The Cmd+K search was not separately shot. |
| 3 | Finder file copy: Cmd+V attaches with real name; Shift+Cmd+V too; outside a composer pastes text | PASS | doc.pdf, notes2.txt, x.command, page.html attached by name (04, 05, 07, 34). Shift+Cmd+V outside a composer (CaptureBox) pastes the path as text (41). |
| 4 | Screenshot: PNG on clipboard attaches pasted.jpg; TSV text + picture pastes text only | PASS | pasted.jpg chip (06, 07; Preview title "pasted.jpg"). Text+PNG pasted as text only (09-tsv-retry, 09-tsv-html). |
| 5 | Paperclip native multi-select dialog | PASS | Cmd+Shift+G path, Cmd+A, Open: alpha.txt and beta.txt became chips (18, 19). |
| 6 | 26 MB file shows over-limit error chip | PASS (see note) | A chip was shown (06); verify the exact wording in 06-png-and-big.jpg. |
| 7 | Copy on image attachment puts image data on the clipboard; Copy on the PDF puts a file URL | PASS | Image: TIFF/PNGf/JPEG types. PDF: `furl` pointing at the temp copy `.../attachments/temp/open/<id>/doc.pdf` (12, 13). |
| 8 | Save to...: dialog defaults to the file name; copy matches | PASS | Dialog 14-save-dialog.jpg; saved file `cmp` identical to doc.pdf. |
| 9 | Drag from Finder onto a composer (outline + attach on drop) | BLOCKED | Cannot synthesise a native Finder file drag (cliclick/System Events give no NSDraggingSession with file URLs). Task drag-reorder also not exercised. |
| 10 | Open guard | PASS | PNG and PDF opened in Preview (15, 15b). x.command: not run, shown in Finder, toast "Shown in Finder" (16). page.html: not opened in a browser, revealed in Finder (17). Preview quit, Finder windows closed. |
| 11 | Copy a whole Comment with files, paste in another Task's comment box | FAIL | Comment (text, doc.pdf, alpha.txt) copied: clipboard held only text (utf8, ut16, string, plus WebKit custom data), no file or marker. Cmd+V and Shift+Cmd+V into another Task's comment box pasted only the text, no files re-attached (36, 38-38d). The copy used the in-app Copy icon on the comment (`copyWithAttachments`, sets `application/x-mnemora-attachments`). Journal-entry copy not tried. Needs a look: either the custom MIME is dropped by the Tauri webview pasteboard, or the payload is not decoded on paste. |
| 12 | Sub-tasks sanity | PASS | Parent with 2 Sub-tasks; ticking the parent shows the toast "Completed Parent QA and 2 sub-tasks"; Undo works (toast Undo and the Activity row Undo both restored parent and sub-tasks, 50, 54). Activity shows "Sub-task added" rows, "Done with 2 sub-tasks" row with Undo (47, 48). |
| 13 | Focus | PASS | Tab shows the halo on Inbox/Add-sub-task buttons (55, 56); the Comment composer shows only its frame ring, no inner square (57). |
| 14 | Console/log | PASS with notes | No panics; one benign ResizeObserver error and one svelte warn (see above). |

## Housekeeping
Sandbox quit by PID (Cmd+Q) and the dev script stopped; the vite/cargo/target-debug processes are gone. Production (PID 61256) was not touched. Preview and my Finder windows closed. Test files live only in the session scratchpad.
