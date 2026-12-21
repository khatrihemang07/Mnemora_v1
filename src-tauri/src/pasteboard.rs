//! The macOS pasteboard seams the webview cannot give: files copied in Finder, a copied picture
//! as a file, Copy of an Attachment, and the Paste and Match Style action. Every function here is
//! a thin call into `AppKit` (nothing to test without a window server); the decisions around them
//! live in `native_files` and are tested there.
#![allow(unsafe_code)]

use std::path::{Path, PathBuf};

use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, ClassType, MainThreadMarker, sel};
use objc2_app_kit::{
    NSApplication, NSAttributedStringAppKitDocumentFormats, NSBitmapImageFileType,
    NSBitmapImageRep, NSImage, NSPasteboard, NSPasteboardTypePNG, NSPasteboardTypeRTF,
    NSPasteboardTypeString, NSPasteboardTypeTIFF, NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSAttributedString, NSDictionary, NSString, NSURL};

/// Where the pasteboard's file URLs point (files and folders; web links are left out).
pub fn file_paths() -> Vec<PathBuf> {
    let pb = NSPasteboard::generalPasteboard();
    let classes = NSArray::from_slice(&[NSURL::class()]);
    // SAFETY: `NSURL` is a class the pasteboard can read, and no options are passed.
    let Some(objects) = (unsafe { pb.readObjectsForClasses_options(&classes, None) }) else {
        return Vec::new();
    };
    objects
        .iter()
        .filter_map(|o| o.downcast::<NSURL>().ok())
        .filter(|url| url.isFileURL())
        .filter_map(|url| url.path().map(|p| PathBuf::from(p.to_string())))
        .collect()
}

/// Whether the pasteboard holds any text: a picture that comes with text (cells copied from a
/// spreadsheet) is a text paste, not a file.
pub fn has_text() -> bool {
    let pb = NSPasteboard::generalPasteboard();
    // SAFETY: a constant `AppKit` defines.
    pb.stringForType(unsafe { NSPasteboardTypeString })
        .is_some_and(|s| s.length() > 0)
}

/// The pasteboard's plain string type, when it has one.
pub fn string() -> Option<String> {
    let pb = NSPasteboard::generalPasteboard();
    // SAFETY: a constant `AppKit` defines.
    pb.stringForType(unsafe { NSPasteboardTypeString })
        .map(|s| s.to_string())
}

/// The text of the pasteboard's RTF, with the formatting dropped; `None` when it holds no RTF.
pub fn rtf_text() -> Option<String> {
    let pb = NSPasteboard::generalPasteboard();
    // SAFETY: a constant `AppKit` defines.
    let data = pb.dataForType(unsafe { NSPasteboardTypeRTF })?;
    // SAFETY: no document attributes are asked for, so the dictionary's type is never read.
    let text = unsafe {
        NSAttributedString::initWithRTF_documentAttributes(NSAttributedString::alloc(), &data, None)
    }?;
    Some(text.string().to_string())
}

/// A picture on the pasteboard (a screenshot) as PNG bytes; TIFF, the other common type, is converted.
pub fn image_png() -> Option<Vec<u8>> {
    let pb = NSPasteboard::generalPasteboard();
    // SAFETY: both are constants `AppKit` defines.
    if let Some(png) = pb.dataForType(unsafe { NSPasteboardTypePNG }) {
        return Some(png.to_vec());
    }
    let tiff = pb.dataForType(unsafe { NSPasteboardTypeTIFF })?;
    let rep = NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &tiff)?;
    // SAFETY: no properties are passed, so the dictionary's value type is never read.
    let png = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(png.to_vec())
}

/// Puts a picture on the pasteboard as an image; false when `AppKit` cannot read the file as one.
pub fn write_image(path: &Path) -> bool {
    let image = NSImage::initWithContentsOfFile(
        NSImage::alloc(),
        &NSString::from_str(&path.to_string_lossy()),
    );
    let Some(image) = image else { return false };
    write_object(ProtocolObject::from_ref(&*image))
}

/// Puts a file on the pasteboard as a file URL: Finder, Mail and Slack paste it as that file.
pub fn write_file(path: &Path) -> bool {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    write_object(ProtocolObject::from_ref(&*url))
}

fn write_object(object: &ProtocolObject<dyn NSPasteboardWriting>) -> bool {
    let pb = NSPasteboard::generalPasteboard();
    pb.clearContents();
    pb.writeObjects(&NSArray::from_slice(&[object]))
}

/// Runs Paste and Match Style on the focused field: the responder chain handles `pasteAsPlainText:`
/// as it would from the menu item macOS has but Tauri cannot build. Must run on the main thread.
pub fn paste_as_plain_text() -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(mtm);
    // SAFETY: a selector sent down the responder chain; a view that lacks it ignores it.
    unsafe { app.sendAction_to_from(sel!(pasteAsPlainText:), None, None) }
}
