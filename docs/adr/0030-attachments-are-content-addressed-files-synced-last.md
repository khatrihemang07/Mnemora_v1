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
