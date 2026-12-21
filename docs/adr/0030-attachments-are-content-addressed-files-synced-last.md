# Attachments are content-addressed files, synced after all other data

The person wants photos and files on Comments, Entries and Task notes, on both devices. Sync (ADR 0017, ADR 0008) moves JSON records, never purges the change log, and caps a frame at 8 MB, so files cannot ride inside records.

We split an **Attachment** in two:

- An **Attachment row** (owner kind and id, SHA-256, name, MIME type, size, image size, order, `deleted_at`) is an ordinary syncable record: soft-deleted with its owner, restored by Undo, logged in Activity.
- The **file** lives once on disk at `attachments/<sha[0..2]>/<sha>`, with a small thumbnail beside it. The same bytes attached in several places are one file. Originals are kept as attached, up to 25 MB each.

Files move over their own sync channel, after the record stream: the peers trade "have / want" lists of hashes, send thumbnails first and full files last, in chunks under the frame cap, and check the hash on arrival. Real data is never queued behind a large file. Until a file arrives, its thumbnail shows a small badge.

A file is removed from disk when no live Attachment row has referred to it for 30 days. Backups include the attachments folder. Search matches file names; the AI sees that a file is attached but never its contents.

## Considered Options

- **Files inside records (base64)**: rejected; the change log never purges, and frames cap at 8 MB.
- **Metadata only, file stays on its device**: rejected; the person wants a photo added on the phone to appear on the Mac.
- **Download on tap**: rejected; the other device may be unreachable at that moment.

## Consequences

- A new `Channel` in the sync frame layer, and a have/want step after the record stream.
- A Comment or Entry is valid with text or at least one Attachment.
- New pinned dependencies for the file picker and the clipboard.

## Implementation notes

- **A crate of its own.** Attachments live in `crates/attachments`, not in core: two Modules own text that carries files (Todo's Comments and Task notes, the Journal's Entries), and Modules never import each other. Core holds only the contract, `mnemora_core::attach` (owner kinds, `StagedFile`, `AttachmentHooks`), which the Attachments Module registers when it is built. Owners attach, remove, count, search and cascade through it, inside their own transaction.
- **Staging.** An import writes the file into the store at once and returns a `StagedFile`; no row exists until a create or edit command takes the staged file back. Files nothing ever attached are freed by the same 30-day rule as removed ones.
- **A Comment or Entry made of files alone** is valid and syncs: a received blank text is accepted, because the files arrive as their own records.
- **Owner delete.** An owner's soft delete stamps its files' rows with its own `deleted_at`; Undo restores exactly the rows with that stamp, so a file removed on its own earlier stays removed. A stamp is moved on a millisecond if a file of the owner was removed at it.
- **Where the files are.** `attachments/<sha[0..2]>/<sha>` and `<sha>.thumb.jpg` beside the database (or told to the connection, for an in-memory test database). A backup mirrors the folder as hard links beside the backup file (`<backup>.db.attachments`) and rotates with it.
- **The file channel.** Files ride the same connection as records, as `Blob*` messages (`crates/sync/src/blobs.rs`), not a second socket. Sync reaches the files only through `mnemora_core::blobs::BlobStore`, which the Attachments Module hands out (`Module::blobs`). A Hello carries `blobs: true` when a device can move files; with an older peer neither side ever sends a file message. When a record round is done both ways each side sends `BlobWant` (thumbnails and files it lacks, each with how many bytes of it already arrived), the other sends thumbnails first, then files smallest first, 1 MB chunks (base64 in a JSON frame, one in flight, each acknowledged) and `BlobDone`. A round of records starting (the other device's Hello, a local change) stops the sending at once and the exchange starts afresh after the round, so records never queue behind files. Parts live in `attachments/incoming/<sha>.file` (a week, then the clean-up removes them); the last chunk is hashed from disk (`Store::adopt_part`) and a file that fails is discarded and fetched whole next session. A stored file raises `RemoteChanged` for the Attachments Module, which the app turns into the Todo and Journal change events so the cloud badge clears; nothing polls.
- **Pasted bytes are a raw IPC body.** `attachment_import_bytes` takes its bytes as the raw request body (`tauri::ipc::Request`), with the name and clipboard type in percent-encoded `x-name` and `x-mime` headers, because a `Vec<u8>` argument is a JSON number array (a 25 MB paste would be about 100 MB of JSON). tauri-specta cannot type that, so the command is outside the generated bindings: `invoke_handler_for!` routes it by name and `src/lib/ipc/import-bytes.ts` is its typed wrapper.
- **Android pickers, apps and the share sheet need no plugin.** The page reaches Kotlin the way it already reaches the system bars: a `@JavascriptInterface` object, `window.MnemoraAttachments` (`AttachmentWebBridge.kt`), whose calls that open a screen answer later through `window.__mnemoraAttachResult(id, json)`. `AttachmentActions.kt` holds the Photo Picker (`PickMultipleVisualMedia`), Camera (`TakePicture` into a FileProvider URI), File (`OpenMultipleDocuments`), the clipboard, and open, copy, share and "Save to…" (`CreateDocument`); the native Task sheet uses the same class. A content URI becomes a named copy in `cache/attach-in/<uuid>/` (display name and size kept, a file over 25 MB never copied), Rust imports it with `attachment_import_path`, and the copy is deleted straight after (anything left is swept after a day). A stored file is shown to other apps as a copy under its own name in `cache/attach-out/`; the FileProvider serves only those two cache folders. `attachment_open` stays the desktop's: on Android the adapter's `openAttachment` starts `ACTION_VIEW` with a FileProvider URI instead of calling it.
- **Share → Mnemora.** `MainActivity` takes `ACTION_SEND` and `ACTION_SEND_MULTIPLE` (image, video, application, text/plain, any type), copies the files on a thread, holds them in `ShareInbox`, and tells the page with a `mnemora-share` event; a cold start's page asks once as it starts. The page's `share.svelte.ts` puts them in an inbox the Journal composer takes, so the Entry is unsaved until finished. The share sheet shows the activity's label, so Sandbox and Production each appear under their own name. Not a `mnemora://` link: tao only turns an intent's data URL into one.
- **The native Task sheet** (ADR 0025) shows the same files from the snapshot: paths of the file and its thumbnail, `size_text` worded in Rust, and `file_present` for the cloud badge. `import_file` brings a picked copy into the store and answers with the staged file the Comment write takes back. Rust adds `file_remove` (with an Undo through the new `AttachmentHooks::restore`).
