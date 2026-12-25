//! System notifications. Clicking one opens the page it is about. A notification carries
//! only the name of that page.

use crate::watch::{self, Visit};
use tauri::AppHandle;

pub use sys::{ask, prepare, send};

/// Called on a thread of the system.
fn clicked(app: &AppHandle, page: Visit) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || watch::visit(&a, page));
}

#[cfg(target_os = "macos")]
mod sys {
    use super::*;
    use block2::{DynBlock, RcBlock};
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
    use objc2::{define_class, msg_send, AnyThread};
    use objc2_foundation::{NSBundle, NSError, NSString};
    use objc2_user_notifications::*;
    use std::sync::OnceLock;

    static APP: OnceLock<AppHandle> = OnceLock::new();

    define_class!(
        // SAFETY: NSObject has no requirements for subclasses, and there is no Drop.
        #[unsafe(super(NSObject))]
        #[name = "GigaBellyNotices"]
        struct Delegate;

        unsafe impl NSObjectProtocol for Delegate {}

        unsafe impl UNUserNotificationCenterDelegate for Delegate {
            #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
            fn received(&self, _center: &UNUserNotificationCenter, response: &UNNotificationResponse, done: &DynBlock<dyn Fn()>) {
                let id = response.notification().request().identifier().to_string();
                if let (Some(app), Some(page)) = (APP.get(), Visit::named(&id)) {
                    clicked(app, page);
                }
                done.call(());
            }
        }
    );

    /// The system raises an exception for a program outside of an app bundle, as in
    /// `tauri dev`.
    fn center() -> Option<Retained<UNUserNotificationCenter>> {
        NSBundle::mainBundle().bundlePath().to_string().ends_with(".app").then(UNUserNotificationCenter::currentNotificationCenter)
    }

    /// Must run before the app has finished launching, to receive the click that launched it.
    pub fn prepare(app: &AppHandle) {
        let Some(center) = center() else { return };
        let _ = APP.set(app.clone());
        // SAFETY: plain initialization of an NSObject subclass without fields.
        let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(), init] };
        center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        // The center holds only a weak reference.
        std::mem::forget(delegate);
    }

    /// Asks for permission. The system shows the question only once.
    pub fn ask() {
        let Some(center) = center() else { return };
        let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
        center.requestAuthorizationWithOptions_completionHandler(options, &RcBlock::new(|_: Bool, _: *mut NSError| {}));
    }

    /// An unread notification about the same page is replaced.
    pub fn send(_: &AppHandle, title: &str, body: &str, page: Visit) {
        let Some(center) = center() else { return };
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setBody(&NSString::from_str(body));
        content.setSound(Some(&UNNotificationSound::defaultSound()));
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str(page.name()), &content, None);
        center.addNotificationRequest_withCompletionHandler(&request, None);
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use tauri_winrt_notification::{Sound, Toast};

    pub fn prepare(_: &AppHandle) {}
    pub fn ask() {}

    pub fn send(app: &AppHandle, title: &str, body: &str, page: Visit) {
        // Windows accepts only the id of an installed program. The installer registers ours.
        let id = if cfg!(debug_assertions) { Toast::POWERSHELL_APP_ID } else { &app.config().identifier };
        let a = app.clone();
        let toast = Toast::new(id).title(title).text1(body).sound(Some(Sound::Default)).on_activated(move |_| {
            clicked(&a, page);
            Ok(())
        });
        let _ = toast.show();
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod sys {
    use super::*;
    pub fn prepare(_: &AppHandle) {}
    pub fn ask() {}
    pub fn send(_: &AppHandle, _: &str, _: &str, page: Visit) {
        let _ = (clicked, page.name());
    }
}
