//! The few calls of AppKit the other modules and an application's own AppKit pieces stand on: the view GPUI draws
//! into, a rectangle of the window in its coordinates, a call that runs also while a menu or a panel is open, and
//! (`appkit/window.rs`) what a window needs beyond GPUI's.

mod window;

pub use window::*;

use std::cell::RefCell;

use gpui_kit::{Bounds, Pixels, Window};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::NSView;
use objc2_foundation::{NSArray, NSPoint, NSRect, NSRunLoopCommonModes, NSSize};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// The `NSWindow` content view GPUI draws into.
pub fn ns_view(window: &Window) -> Option<Retained<NSView>> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else { return None };
    let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    Some(view.retain())
}

/// A rectangle of GPUI's window coordinates (points, origin at the top-left of the content) in the
/// coordinates of the window's content view.
pub fn view_rect(view: &NSView, bounds: Bounds<Pixels>) -> NSRect {
    let (x, y) = (f32::from(bounds.origin.x) as f64, f32::from(bounds.origin.y) as f64);
    let (width, height) = (f32::from(bounds.size.width) as f64, f32::from(bounds.size.height) as f64);
    let y = if view.isFlipped() { y } else { view.bounds().size.height - y - height };
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

struct DelayedIvars {
    call: RefCell<Option<Box<dyn FnOnce()>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GpuiLibDelayedCall"]
    #[ivars = DelayedIvars]
    struct DelayedCall;

    impl DelayedCall {
        #[unsafe(method(fire:))]
        fn fire(&self, _argument: Option<&AnyObject>) {
            if let Some(call) = self.ivars().call.borrow_mut().take() {
                call();
            }
        }
    }
);

/// Runs `call` on the main thread after `seconds`, in the common run-loop modes: also while a menu
/// is being tracked or a modal panel is open. GPUI's own tasks do NOT run then (AppKit's nested
/// run loop is entered from a main-queue block, and the main queue does not re-enter), so this is
/// how a probe or a test closes a menu (`NSMenu.cancelTracking`) or a panel that it opened.
pub fn after_delay_in_common_modes(seconds: f64, call: impl FnOnce() + 'static) {
    let mtm = MainThreadMarker::new().expect("main thread");
    let this = DelayedCall::alloc(mtm).set_ivars(DelayedIvars { call: RefCell::new(Some(Box::new(call))) });
    let this: Retained<DelayedCall> = unsafe { msg_send![super(this), init] };
    let modes = NSArray::from_slice(&[unsafe { NSRunLoopCommonModes }]);
    let nil: Option<&AnyObject> = None;
    // The run loop retains the receiver until the call fires.
    let _: () = unsafe {
        msg_send![&*this, performSelector: sel!(fire:), withObject: nil, afterDelay: seconds, inModes: &*modes]
    };
}
