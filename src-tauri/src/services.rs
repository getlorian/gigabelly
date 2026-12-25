//! "Scan with GigaBelly" in the context menu of Finder. Info.plist declares the service.

use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{define_class, msg_send, AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSPasteboard, NSPasteboardTypeFileURL};
use objc2_foundation::{NSString, NSURL};
use std::path::PathBuf;
use std::sync::OnceLock;
use tauri::AppHandle;

static APP: OnceLock<AppHandle> = OnceLock::new();

define_class!(
    // SAFETY: NSObject has no requirements for subclasses, and there is no Drop.
    #[unsafe(super(NSObject))]
    #[name = "GigaBellyServices"]
    struct Provider;

    impl Provider {
        // The name matches NSMessage in Info.plist.
        #[unsafe(method(scanFolder:userData:error:))]
        fn scan_folder(&self, board: &NSPasteboard, _data: Option<&NSString>, _error: *mut *mut NSString) {
            if let (Some(app), Some(path)) = (APP.get(), folder(board)) {
                crate::scan_folder(app, path);
            }
        }
    }
);

fn folder(board: &NSPasteboard) -> Option<PathBuf> {
    // SAFETY: a constant of AppKit.
    let kind = unsafe { NSPasteboardTypeFileURL };
    let url = NSURL::URLWithString(&*board.pasteboardItems()?.firstObject()?.stringForType(kind)?)?;
    // Finder may refer to the file by number instead of by path.
    let path = PathBuf::from(url.filePathURL()?.path()?.to_string());
    path.is_dir().then_some(path)
}

pub fn offer(app: &AppHandle) {
    let Some(main) = MainThreadMarker::new() else { return };
    let _ = APP.set(app.clone());
    // SAFETY: plain initialization of an NSObject subclass without fields.
    let provider: Retained<Provider> = unsafe { msg_send![Provider::alloc(), init] };
    // SAFETY: the object implements the method declared in Info.plist.
    unsafe { NSApplication::sharedApplication(main).setServicesProvider(Some(&provider)) };
    // AppKit does not document whether it retains the provider.
    std::mem::forget(provider);
}
