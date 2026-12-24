//! Quick Look. The panel searches the responder chain for a controller, so a small
//! responder is inserted after the window.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSResponder, NSWindow};
use objc2_foundation::{NSString, NSURL};
use std::cell::{OnceCell, RefCell};
use std::path::Path;
use tauri::{AppHandle, Manager};

#[link(name = "Quartz", kind = "framework")]
extern "C" {}

define_class!(
    // SAFETY: NSResponder has no special rules for subclasses and there is no Drop.
    #[unsafe(super(NSResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "BellyPreview"]
    #[ivars = RefCell<Option<Retained<NSURL>>>]
    struct Host;

    impl Host {
        #[unsafe(method(acceptsPreviewPanelControl:))]
        fn accepts(&self, _panel: Option<&AnyObject>) -> bool {
            true
        }
        #[unsafe(method(beginPreviewPanelControl:))]
        fn begin(&self, panel: &AnyObject) {
            // SAFETY: a QLPreviewPanel; it does not retain its data source, but the host is never released.
            let _: () = unsafe { msg_send![panel, setDataSource: self] };
        }
        #[unsafe(method(endPreviewPanelControl:))]
        fn end(&self, panel: &AnyObject) {
            // SAFETY: as above.
            let _: () = unsafe { msg_send![panel, setDataSource: std::ptr::null::<AnyObject>()] };
        }
        #[unsafe(method(numberOfPreviewItemsInPreviewPanel:))]
        fn count(&self, _panel: Option<&AnyObject>) -> isize {
            isize::from(self.ivars().borrow().is_some())
        }
        #[unsafe(method_id(previewPanel:previewItemAtIndex:))]
        fn item(&self, _panel: Option<&AnyObject>, _index: isize) -> Option<Retained<NSURL>> {
            self.ivars().borrow().clone()
        }
    }
);

thread_local! {
    static HOST: OnceCell<Retained<Host>> = const { OnceCell::new() };
}

/// Shows this file, or closes the panel if it already shows it.
pub fn toggle(app: &AppHandle, path: &Path) {
    let (Some(mtm), Some(path)) = (MainThreadMarker::new(), path.to_str()) else { return };
    let Some(window) = app.get_webview_window("main").and_then(|w| w.ns_window().ok()) else { return };
    let Some(class) = AnyClass::get(c"QLPreviewPanel") else { return };
    // SAFETY: on the main thread, with the window Tauri owns and the documented
    // methods of QLPreviewPanel.
    unsafe {
        let window: &NSWindow = &*window.cast();
        HOST.with(|h| {
            let host = h.get_or_init(|| {
                let host = Host::alloc(mtm).set_ivars(RefCell::default());
                let host: Retained<Host> = msg_send![super(host), init];
                host.setNextResponder(window.nextResponder().as_deref());
                window.setNextResponder(Some(&host));
                host
            });
            let url = NSURL::fileURLWithPath(&NSString::from_str(path));
            let same = host.ivars().borrow().as_ref().is_some_and(|u| u.path() == url.path());
            *host.ivars().borrow_mut() = Some(url);
            let panel: Retained<AnyObject> = msg_send![class, sharedPreviewPanel];
            let visible: bool = msg_send![&*panel, isVisible];
            if visible && same {
                let _: () = msg_send![&*panel, orderOut: std::ptr::null::<AnyObject>()];
                return;
            }
            let _: () = msg_send![&*panel, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
            let _: () = msg_send![&*panel, reloadData];
        });
    }
}
