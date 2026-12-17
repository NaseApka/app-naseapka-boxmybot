//! Calls of macOS without a safe replacement (SPEC.md §Volání systému
//! s `unsafe`): the app opened again and notifications (SPEC.md §Běh na
//! pozadí s ikonou).
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send, sel};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSBundle, NSError, NSObject, NSObjectProtocol,
    NSString,
};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};

/// `kCoreEventClass` and `kAEReopenApplication`.
const CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
const REOPEN_APPLICATION: u32 = u32::from_be_bytes(*b"rapp");

/// How long to wait for the system to accept a notification.
const NOTIFY_TIMEOUT: Duration = Duration::from_secs(2);

type Callback = Box<dyn Fn() + Send>;

/// What a click on a notification does; the latest notification sets it.
static ON_CLICK: Mutex<Option<Callback>> = Mutex::new(None);

struct ReopenIvars {
    on_reopen: Box<dyn Fn()>,
}

define_class!(
    // SAFETY: NSObject has no requirements for subclasses and the class does
    // not implement Drop.
    #[unsafe(super(NSObject))]
    #[ivars = ReopenIvars]
    struct ReopenHandler;

    impl ReopenHandler {
        // SAFETY: the signature NSAppleEventManager calls handlers with.
        #[unsafe(method(handleEvent:withReplyEvent:))]
        fn handle(&self, _event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            (self.ivars().on_reopen)();
        }
    }
);

define_class!(
    // SAFETY: NSObject has no requirements for subclasses and the class does
    // not implement Drop.
    #[unsafe(super(NSObject))]
    struct NotificationDelegate;

    // SAFETY: NSObjectProtocol has no requirements.
    unsafe impl NSObjectProtocol for NotificationDelegate {}

    // SAFETY: the methods have the signatures of the protocol and call the
    // completion handler exactly once.
    unsafe impl UNUserNotificationCenterDelegate for NotificationDelegate {
        // Without it nothing is shown while the app is in front.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            done.call((
                UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List,
            ));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            _response: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            if let Some(on_click) = ON_CLICK.lock().unwrap().as_ref() {
                on_click();
            }
            done.call(());
        }
    }
);

// Neither the event manager nor the notification center keeps its handler.
thread_local! {
    static REOPEN: RefCell<Option<Retained<ReopenHandler>>> = const { RefCell::new(None) };
    static DELEGATE: RefCell<Option<Retained<NotificationDelegate>>> = const { RefCell::new(None) };
}

/// Calls `on_reopen` when the user opens the running app again: macOS starts
/// no new process. Call it on the main thread once the event loop runs,
/// because AppKit registers its own handler when it starts.
pub fn on_reopen(on_reopen: impl Fn() + 'static) {
    let this = ReopenHandler::alloc().set_ivars(ReopenIvars {
        on_reopen: Box::new(on_reopen),
    });
    // SAFETY: `init` of NSObject on a freshly allocated object.
    let handler: Retained<ReopenHandler> = unsafe { msg_send![super(this), init] };
    // SAFETY: the handler implements the selector with the expected signature
    // and stays alive in REOPEN until another one replaces it.
    unsafe {
        NSAppleEventManager::sharedAppleEventManager()
            .setEventHandler_andSelector_forEventClass_andEventID(
                &handler,
                sel!(handleEvent:withReplyEvent:),
                CORE_EVENT_CLASS,
                REOPEN_APPLICATION,
            );
    }
    REOPEN.with_borrow_mut(|slot| *slot = Some(handler));
}

/// The notification center raises an exception outside an app bundle
/// (`cargo run`).
fn center() -> Result<Retained<UNUserNotificationCenter>, String> {
    if NSBundle::mainBundle().bundleIdentifier().is_none() {
        return Err("notifications need the app bundle".into());
    }
    Ok(UNUserNotificationCenter::currentNotificationCenter())
}

fn describe(error: &NSError) -> String {
    format!(
        "{} ({} {})",
        error.localizedDescription(),
        error.domain(),
        error.code()
    )
}

/// Asks the user for the permission (the system asks only once) and receives
/// clicks. Call it on the main thread of the core.
pub fn start_notifications() -> Result<(), String> {
    let center = center()?;
    // SAFETY: `init` of NSObject on a freshly allocated object.
    let delegate: Retained<NotificationDelegate> =
        unsafe { msg_send![NotificationDelegate::alloc(), init] };
    center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    DELEGATE.with_borrow_mut(|slot| *slot = Some(delegate));
    let answered = RcBlock::new(|granted: Bool, error: *mut NSError| {
        // SAFETY: the system passes null or an error valid during the call.
        if let Some(error) = unsafe { error.as_ref() } {
            crate::events::warning("notifications", "permission-failed")
                .detail(describe(error))
                .send();
        } else if !granted.as_bool() {
            crate::events::warning("notifications", "permission-denied").send();
        }
    });
    center.requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert,
        &answered,
    );
    Ok(())
}

/// Shows a notification; `on_click` runs when the user clicks it.
pub fn notify(title: &str, text: &str, on_click: impl Fn() + Send + 'static) -> Result<(), String> {
    let center = center()?;
    *ON_CLICK.lock().unwrap() = Some(Box::new(on_click));
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setBody(&NSString::from_str(text));
    // The same id would replace the previous notification.
    let id = format!("{:?}", std::time::SystemTime::now());
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(&id),
        &content,
        None,
    );
    let (sender, receiver) = mpsc::channel();
    // The system calls it on its own queue, not on this thread.
    let added = RcBlock::new(move |error: *mut NSError| {
        // SAFETY: the system passes null or an error valid during the call.
        let error = unsafe { error.as_ref() }.map(describe);
        let _ = sender.send(error);
    });
    center.addNotificationRequest_withCompletionHandler(&request, Some(&added));
    match receiver.recv_timeout(NOTIFY_TIMEOUT) {
        Ok(None) => Ok(()),
        Ok(Some(error)) => Err(error),
        Err(_) => Err("the system did not answer".into()),
    }
}
