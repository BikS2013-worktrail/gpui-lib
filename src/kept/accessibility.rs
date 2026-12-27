//! Lets other programs (a dictation, a text expander) find the drawn field that has the keyboard.
//!
//! GPUI (0.3.0) keeps its accessibility tree on the window's content view, but the first responder
//! is the `GPUIView` inside it. AppKit asks the first responder for the focused element, that view
//! knows nothing of the tree, and the answer is the window: a dictation into such a field could
//! not read it (the sentence round the caret, the selection), and nothing told that a field
//! is a password's. The view is given the missing method, which passes the question on, as
//! `accesskit_macos::add_focus_forwarder_to_window_class` does for windows.
//!
//! Remove this when GPUI answers by itself: untype's `examples/drawn_fields_probe.rs` tells.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Once;
use std::time::Duration;

use gpui_kit::{App, Window, WindowId};
use objc2::ffi::{class_addMethod, object_getClass};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{class, msg_send, sel};
use objc2_app_kit::NSView;

/// The answer of the tree on the view that holds `view`; none when that view has no tree, or the
/// tree nothing with the keyboard.
fn focused_in_tree(view: &NSView) -> *mut AnyObject {
    // SAFETY: called on the main thread, where views live.
    let Some(holder) = (unsafe { view.superview() }) else { return std::ptr::null_mut() };
    // The class as it is, not what `-class` says: the tree's subclass is made at run time.
    // SAFETY: `holder` is a live object.
    let class: &AnyClass = unsafe { &*object_getClass(Retained::as_ptr(&holder).cast()) };
    if !class.name().to_string_lossy().starts_with("AccessKit") {
        return std::ptr::null_mut();
    }
    unsafe { msg_send![&*holder, accessibilityFocusedUIElement] }
}

extern "C-unwind" fn focused_element(view: &NSView, _: Sel) -> *mut AnyObject {
    let found = focused_in_tree(view);
    if found.is_null() { unsafe { msg_send![super(view, class!(NSView)), accessibilityFocusedUIElement] } } else { found }
}

/// Once, before the first field is drawn.
fn teach_view(view: &NSView) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut class: *const AnyClass = unsafe { object_getClass(std::ptr::from_ref(view).cast()) };
        // The class GPUI made, under any subclass the system put over it (observers).
        while let Some(this) = unsafe { class.as_ref() }
            && this.name() != c"GPUIView"
        {
            class = this.superclass().map_or(std::ptr::null(), std::ptr::from_ref);
        }
        if class.is_null() {
            return;
        }
        // SAFETY: the function has the type the encoding says (an object back, self and the selector
        // in), is never unloaded, and the class has no such method of its own: one it had stays.
        unsafe {
            let method: Imp = std::mem::transmute(focused_element as extern "C-unwind" fn(&NSView, Sel) -> *mut AnyObject);
            class_addMethod(class.cast_mut(), sel!(accessibilityFocusedUIElement), method, c"@@:".as_ptr());
        }
    });
}

/// How often, and how many times, the tree is asked until it answers.
const ASK_EVERY: Duration = Duration::from_millis(50);
const ASK_AT_MOST: usize = 20;

/// Called when a field that has the keyboard is drawn: GPUI builds its tree only after a first
/// question, and a dictation asks once. So the window is asked here, once in its life; again for a
/// second at most when GPUI is not ready to answer (seen once in six runs of a probe).
pub(super) fn make_findable(window: &Window, cx: &mut App) {
    thread_local!(static ASKED: RefCell<HashSet<WindowId>> = RefCell::default());
    let handle = window.window_handle();
    if !ASKED.with(|asked| asked.borrow_mut().insert(handle.window_id())) {
        return;
    }
    let Some(view) = crate::appkit::ns_view(window) else { return };
    teach_view(&view);
    cx.spawn(async move |cx| {
        let answered = Rc::new(Cell::new(false));
        for _ in 0..ASK_AT_MOST {
            let (view, answers) = (view.clone(), answered.clone());
            // On a turn of the main queue, where GPUI is not in use.
            crate::appkit::after_delay_in_common_modes(0.0, move || answers.set(!focused_in_tree(&view).is_null()));
            cx.background_executor().timer(ASK_EVERY).await;
            if answered.get() {
                return;
            }
            // The next drawing makes the tree. An error: the window is gone.
            if cx.update(|cx| handle.update(cx, |_, window, _| window.refresh())).is_err() {
                return;
            }
        }
    })
    .detach();
}
