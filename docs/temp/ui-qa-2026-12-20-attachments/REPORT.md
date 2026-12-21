# Attachments UI QA, 2026-12-20

Branch `feat/subtasks-attachments` (commits c526dd08, 95b60a2f). Mock backend (`pnpm dev`, port 47821).
Browser: ego-browser, window at left=1920 (built-in Retina display, not the BenQ), dark theme, Dark Reader on.
Desktop 1268x715 viewport; phone 390x844 with touch emulation (CDP touch events).
Methods: file inputs and chooser via `waitForFileChooser().setFiles`; drag-drop via CDP `Input.dispatchDragEvent` with real file paths; paste via `osascript` PNG clipboard plus Cmd+V, rich text via `keyboard.paste({text, html})`. Test files in `/private/tmp/claude-501/qa-files/`.
Mock state resets on every full page load, so some checks were done in one session.

## Bugs (worst first)

### B1. HIGH: phone Comments sheet is unusable (effect_update_depth_exceeded)
- Repro: phone width, open `/todo?task=i-rent`, tap "Add a comment" (opens the Comments sheet), or tap the Comments header and the composer.
- Expected: sheet opens, you can type, attach, send.
- Actual: console shows `Uncaught Svelte error: effect_update_depth_exceeded` (6 to 100 errors, growing on each interaction). Typed text is wiped (two comments typed and sent with Enter never posted). Attaching a file via Attach a file, File and `setFiles` produces no pending chip. The page is also sluggish (one scripted run took more than 2 minutes).
- Cause (from the stack): `src/modules/todo/CommentsSheet.svelte`, the `$effect` at line 74 calls `pending.clear()`. `clear()` reads `this.items` and writes `this.items = []` (`src/lib/attachments/pending.svelte.ts`), so the effect depends on state it writes. Every added file re-triggers it, which clears the chips and the draft. Likely fix: wrap the call in `untrack(() => pending.clear())`.
- Same error also appears when opening `/todo?task=i-hike` and tapping the comment bar. Desktop CommentsSection did not show it.
- Screenshots: `p14-comment-composer.jpg`, `p16a-one-file.jpg`, `p19-comments-sheet-3.jpg`.

### B2. MEDIUM: Journal composer keeps the sent files as chips after Save
- Repro: desktop or phone, Journal composer, paste or attach a file, type text, press Enter or tap the check.
- Expected: composer clears (chips gone).
- Actual: the Entry is saved with the file, but the same chip(s) stay in the composer indefinitely (checked after 3 s). A later text-only Entry did not get the file, so only the display is stale. The person will think the file is still pending and may remove or resend it. Reproduced via Enter and via the check button, both breakpoints.
- Screenshots: `d13c-journal-saved-3s.jpg`, `d13d-stale-chip-resend.jpg`, `d13f-check-save.jpg`, `p18-journal-ten-files-sent.jpg`.

### B3. MEDIUM: dismissing the phone attach menu by tapping outside finishes the open Entry editor
- Repro: phone, open an Entry for edit (tap it), tap its paperclip, then tap outside the menu, over another Entry or the heading.
- Expected: the first tap only closes the menu; editor stays open (the reported risk).
- Actual: the menu closes AND the editor closes (Done is gone). Control without a menu: an outside tap also closes the editor, so the dismissal tap passes through. Escape closes only the menu (editor stays), and a tap on the paperclip itself works.
- Screenshots: `p04-edit-attach-menu.jpg`, `p05c.jpg`. Note: this was tested with synthetic CDP touches; worth one check on the real phone.

### B4. LOW to MEDIUM: Comment edit changes are lost silently
- Edit a Comment, remove or add files, then blur: the edit stays open and nothing is saved (no hint that Enter is required). Close the Task dialog: the file removal is discarded with no warning (verified: reopened comment still had `kitchen-damp.jpg`). Only Enter persists (verified: removing `kitchen-damp.jpg` and adding `img0.jpg`, then Enter, saved both).
- Judgement: confusing. An edit box that stays open on click-away looks saved; add a visible Save/Cancel (or "Enter to save" hint), or save on blur like before.
- Screenshots: `d22-comment-edit.jpg`, `d24-after-blur.jpg`, `d25-after-close.jpg`, `d26-reopened.jpg`, `d28-edit-saved.jpg`.

### Smaller issues
- S1 (low): No drop-zone feedback during drag. A `dragEnter`/`dragOver` over the Journal composer shows no highlight (`d14-dragover.jpg`). The drop itself works.
- S2 (low): Identical bytes are silently deduped. I attached `doc1.pdf` and a second file with the same content; only one chip appeared, with no note. Same bytes = one file is by design, but the person sees a file vanish.
- S3 (low): with 10 pending files the phone composer grows to half the screen (no max-height or scroll); the send row still reachable (`p17-journal-pending-many.jpg`).
- S4 (low): the mock's `arrive(sha)` does not refresh the list; the cloud badge clears only after leaving and re-entering Journal (`d04-after-arrive.jpg`). The sha is `fakeSha('menu')`, not the bare seed. Probably mock only (no event in the mock).
- S5 (low): Comment layout differs by breakpoint: desktop shows files then timestamp (`d05-task-rent.jpg`), phone shows timestamp then files (`p13-rent-comments-open.jpg`). In Journal edit, the files strip moves above the text while read view has it below (`d16-entry-click.jpg`), so text jumps when entering edit.
- S6 (info): desktop menu "Copy" on an SVG seed picture toasts "Couldn't copy the file" (browser clipboard cannot take SVG in the mock). Not tested with a real PNG file because the Entry file menu on pasted PNG was not exercised. Show in Finder shows no toast in the browser mock; Save to… shows nothing visible.
- S7 (info): the cloud toast overlaps the right half of the Journal composer (`d02-cloud-toast.jpg`). Fine, it is a toast.

## Pass / fail

| # | Check | Result | Screenshots / notes |
|---|---|---|---|
| 1 | Strip display: thumbs first, then file chips | PASS | `d05-task-rent.jpg`, `p13-rent-comments-open.jpg`, `p06-task-hike.jpg`, `d01-journal.jpg` |
| 1 | Comments fold on phone: latest Comment with its thumbs, then "Show all" | PASS | `p20-comments-fold.jpg` (3 comments; desktop lists all, `d34-three-comments-desktop.jpg`) |
| 1 | Layout, alignment, spacing | PASS with S5 | |
| 2 | Cloud badge shows; tap toast "Arrives when your other device syncs" | PASS | `d02-cloud-toast.jpg` |
| 2 | After `arrive`, badge clears | PASS with S4 | `d04-after-arrive.jpg` (after re-entering Journal) |
| 3 | Paperclip on desktop: picker, multi-file | PASS | `d06-pending-chips.jpg` |
| 3 | Phone paperclip menu: Photos, Camera, File | PASS (Journal, Task notes, Entry edit) | `p02-attach-menu.jpg`, `p08-notes-paperclip.jpg`; Comments sheet blocked by B1 |
| 3 | Pending chips (thumb, name, size, X); X removes | PASS (X is 36x44 on phone) | `d06-pending-chips.jpg`, `p17-journal-pending-many.jpg` |
| 3 | File over 25 MB: inline error, not sent | PASS | `d07-toobig.jpg` ("Over 25 MB: not sent") |
| 3 | Send Comment with files and no text | PASS (desktop) / FAIL (phone, B1) | `d08-sent-no-text.jpg` |
| 3 | Send text plus files | PASS (desktop, Journal phone) | `d09-paste-comment.jpg`, `p18-journal-ten-files-sent.jpg` |
| 4 | Cmd+V image: Comment box | PASS | no junk text |
| 4 | Cmd+V image: Journal composer | PASS | `d11-paste-journal.jpg` |
| 4 | Cmd+V image: Task notes editor | PASS | `d10-paste-notes.jpg`, no junk text |
| 4 | Plain text paste still text | PASS | Comment box |
| 4 | Rich paste still converts in Journal | PASS | `d12-paste-rich.jpg` (heading, list, bold became Markdown) |
| 5 | Drag-drop onto composer attaches (images and txt) | PASS | `d15-dropped.jpg`; S1 |
| 6 | Edit Comment: existing files as chips with X; add; remove; Save persists | PASS (Enter) | `d27`/`d28` |
| 6 | Edit Entry: add and remove, Done persists | PASS | `d16`, `d17`, `d18` |
| 6 | Remove last file of text-less Comment refused with message | PASS | toast "A comment needs text or a file." `d29-remove-last-file-refused.jpg` |
| 7 | Right-click menu: Copy, Show in Finder, Save to…, Remove | PASS | `d19-context-menu.jpg` |
| 7 | Phone long-press menu: Copy, Share, Save to…, Remove | PASS | `p10-longpress-menu.jpg` |
| 7 | Remove then Undo restores | PASS | `d20`, `d21-after-undo.jpg`; toast "Removed … Undo" |
| 7 | Click file calls open | PASS (mock opens the image/data URL in a new tab) | |
| 8 | Copy Comment, paste into another Task: text plus same files | PASS | `d31-paste-comment.jpg` |
| 8 | Journal "Copy text", paste: text plus files | PASS | `d33-paste-entry.jpg` (re-attached both files, incl. the not-yet-arrived one) |
| 9 | Pending file saved with Entry on Enter/finish | PASS (saved) / FAIL display B2 | |
| 9 | Dismissing phone attach menu must not finish Entry editor | FAIL (B3) | `p05c.jpg` |
| 10 | Phone Task notes edit: paperclip works | PASS (risk not reproduced) | `p08-notes-paperclip.jpg`; attach via File also worked (`p09-notes-attached.jpg`) |
| 11 | Comment edit saves only on Enter | CONFUSING (B4) | |
| 12 | Activity page attachment rows | NOT SUPPORTED by mock (Activity uses its own seed; nothing after attach or remove) | `d35-activity.jpg` |
| 13 | Console errors | FAIL on phone (B1); desktop clean (0 errors) | |
| 13 | Touch targets | PASS (X 36x44, menu items about 48 high) | |
| 13 | Long names truncate | PASS | long name ellipsised in pending chip (`p18-journal-ten-files-sent.jpg`) |
| 13 | 8+ files wrap | PASS (8 thumbs wrap to 2 rows plus chips) | `p17`, `p18` |
| 13 | Dark theme | PASS (Dark Reader on, no colour issues seen); Light theme not checked (Dark Reader blocks it) | |

## Housekeeping
Vite stopped; ego-browser task space closed; no app code edited; files only under this folder (plus scratch under `/private/tmp/claude-501/`).
