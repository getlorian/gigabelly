//! App icons as shown in the Dock.

use objc2::rc::autoreleasepool;
use objc2::AnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
use std::path::Path;

/// Returns a PNG with transparent corners. The system picks the representation
/// that suits `side`.
pub fn png(app: &Path, side: f64) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(app.to_str()?));
        let mut frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side));
        // SAFETY: the rectangle is local and outlives the call; a null context and hints are allowed.
        let picture = unsafe { image.CGImageForProposedRect_context_hints(&mut frame, None, None) }?;
        let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &picture);
        // SAFETY: an empty dictionary has no values of a wrong type.
        let data = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(data.to_vec())
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn draws_an_app() {
        let png = super::png("/System/Applications/Calculator.app".as_ref(), 160.0).unwrap();
        assert!(png.starts_with(b"\x89PNG") && png.len() > 2_000);
    }
}
