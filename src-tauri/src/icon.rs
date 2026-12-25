//! App icons as shown in the Dock.

use objc2::rc::autoreleasepool;
use objc2::AnyThread;
use belly_core::apps::Face;
use objc2_app_kit::{NSBezierPath, NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace, NSGraphicsContext, NSImage, NSWorkspace};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
use std::path::Path;

/// Returns a PNG with transparent corners. The system picks the representation
/// that suits `side`.
pub fn png(face: &Face, side: f64) -> Option<Vec<u8>> {
    match face {
        Face::App(app) => of_app(app, side),
        Face::Cover(picture) => of_cover(picture, side),
    }
}

/// The lower square of a cover, in the shape of an app icon.
fn of_cover(picture: &Path, side: f64) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(picture.to_str()?))?;
        let width = image.size().width.min(image.size().height);
        // SAFETY: without planes the object allocates its own buffer for the given format.
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(), std::ptr::null_mut(), side as isize, side as isize, 8, 4, true, false, NSDeviceRGBColorSpace, 0, 0,
            )
        }?;
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        // Margin and corners of the macOS icon grid.
        let (edge, inner) = (side * 0.098, side * 0.804);
        let frame = NSRect::new(NSPoint::new(edge, edge), NSSize::new(inner, inner));
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(frame, inner * 0.225, inner * 0.225).addClip();
        let from = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, width));
        image.drawInRect_fromRect_operation_fraction(frame, from, NSCompositingOperation::SourceOver, 1.0);
        NSGraphicsContext::restoreGraphicsState_class();
        encode(&rep)
    })
}

fn encode(rep: &NSBitmapImageRep) -> Option<Vec<u8>> {
    // SAFETY: an empty dictionary has no values of a wrong type.
    let data = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
    Some(data.to_vec())
}

fn of_app(app: &Path, side: f64) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(app.to_str()?));
        let mut frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side));
        // SAFETY: the rectangle is local and outlives the call; a null context and hints are allowed.
        let picture = unsafe { image.CGImageForProposedRect_context_hints(&mut frame, None, None) }?;
        let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &picture);
        encode(&rep)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn draws_an_app() {
        let png = super::png(&super::Face::App("/System/Applications/Calculator.app".into()), 160.0).unwrap();
        assert!(png.starts_with(b"\x89PNG") && png.len() > 2_000);
    }
}
