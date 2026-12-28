//! What AppKit's windows need beyond GPUI's: the `NSWindow` of a GPUI window, an AppKit view in one, a window with no
//! ground of its own, and the windows that never take the keyboard.
//!
//! The rules of the keyboard replace methods of GPUI's window classes, once for the whole program: an application must
//! use [`restrict`] and [`never_key_with_key_look`] and never replace `canBecomeKeyWindow`, `canBecomeMainWindow` or
//! `hasKeyAppearance` itself, or the marks made here stop counting.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Mutex;

use gpui_kit::{AnyWindowHandle, App, AppContext, Entity, NativeView, Render, Styled, Task, Window, WindowOptions};
use objc2::ffi::{OBJC_ASSOCIATION_RETAIN_NONATOMIC, class_replaceMethod, objc_getAssociatedObject, objc_setAssociatedObject};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::sel;
use objc2_app_kit::{NSView, NSWindow};
use objc2_foundation::NSNumber;

use super::ns_view;

/// The `NSWindow` of a GPUI window.
pub fn ns_window(window: &Window) -> Option<Retained<NSWindow>> {
    ns_view(window)?.window()
}

/// `gpui_kit::open_window` for a window whose own background shows (a popover's material, a clear
/// panel, the desktop-tinted `windowBackgroundColor`): `gpui_kit::open_window` paints the theme's
/// background behind the root view, here nothing is painted. Open it with
/// `WindowBackgroundAppearance::Transparent`.
pub fn open_clear_window<V: Render>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui_kit::Result<(AnyWindowHandle, Entity<V>)>> {
    let built = Rc::new(RefCell::new(None));
    let made = built.clone();
    let window = cx.open_window(options, move |window, cx| {
        let view = build(window, cx);
        *made.borrow_mut() = Some(view.clone());
        cx.new(|cx| gpui_kit::base::Root::new(view, window, cx).bg(gpui_kit::transparent_black()))
    });
    cx.spawn(async move |_| {
        let window = window.await?;
        let view = built.borrow_mut().take().ok_or_else(|| std::io::Error::other("the window was not built"))?;
        Ok((window.into(), view))
    })
}

/// Attach `view` (a live `NSView` that is in no view hierarchy) to `window`. GPUI retains it and
/// from then on decides its frame, visibility and order; keep the handle while the view is shown.
///
/// GPUI 0.3 composites the view beneath its own content and shows it wherever the handle is used as an
/// element; the view gets the mouse over its area and, while its focus handle is focused, the keyboard
/// straight from AppKit. It is rectangular and opaque to GPUI (no corner radius, opacity or transform
/// applies to it); content painted after it is drawn over it, content painted before it is hidden by it;
/// it is shown once per frame and belongs to the window it was made in.
pub fn native_view(view: &NSView, window: &mut Window, cx: &mut App) -> gpui_kit::Result<NativeView> {
    let pointer = NonNull::from(view).cast::<c_void>();
    // SAFETY: `view` is a live NSView; the caller passes one that has no superview.
    unsafe { NativeView::new(pointer, window, cx) }
}

/// Marks a window that must not become key (`NEVER_KEY`) or main (`NEVER_MAIN`). Only the addresses
/// are used, as keys of associated objects.
static NEVER_KEY: u8 = 0;
static NEVER_MAIN: u8 = 0;

fn mark(window: &AnyObject, key: &'static u8) {
    let yes = NSNumber::numberWithBool(true);
    // SAFETY: the key is a static address, and the window retains the number.
    unsafe {
        objc_setAssociatedObject(
            std::ptr::from_ref(window).cast_mut(),
            std::ptr::from_ref(key).cast(),
            Retained::as_ptr(&yes).cast_mut().cast(),
            OBJC_ASSOCIATION_RETAIN_NONATOMIC,
        );
    }
}

fn is_marked(window: &AnyObject, key: &'static u8) -> bool {
    // SAFETY: the window is alive; the object is not used.
    !unsafe { objc_getAssociatedObject(window, std::ptr::from_ref(key).cast()) }.is_null()
}

extern "C-unwind" fn can_become_key(this: &AnyObject, _cmd: Sel) -> Bool {
    Bool::new(!is_marked(this, &NEVER_KEY))
}

extern "C-unwind" fn can_become_main(this: &AnyObject, _cmd: Sel) -> Bool {
    Bool::new(!is_marked(this, &NEVER_MAIN))
}

/// GPUI's own class of a window (`GPUIPanel`, `GPUIWindow`), under the ones the system may have put
/// on top (key-value observing).
pub fn gpui_class(window: &NSWindow) -> Option<&'static AnyClass> {
    let object: &AnyObject = window;
    let mut class = Some(object.class());
    while let Some(candidate) = class {
        if candidate.name().to_bytes().starts_with(b"GPUI") {
            return Some(candidate);
        }
        class = candidate.superclass();
    }
    None
}

/// Makes `window` answer NO to `canBecomeMainWindow` (and to `canBecomeKeyWindow` when
/// `never_key`). GPUI's window classes answer YES to both and cannot be
/// subclassed from outside, so the two methods of its class are replaced, once, by ones that say NO
/// for a window marked here and YES for every other, as GPUI's do.
///
/// Never by giving the window another class (`object_setClass`): AppKit observes its windows
/// itself, which already gives them a class of their own, and a window that loses it raises an
/// exception when it is freed ("Cannot remove an observer … `_windowLayerContext`").
pub fn restrict(window: &NSWindow, never_key: bool) {
    static REPLACED: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    let Some(class) = gpui_class(window) else { return };
    {
        let mut replaced = REPLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let address = std::ptr::from_ref(class) as usize;
        if !replaced.contains(&address) {
            replaced.push(address);
            type Answer = extern "C-unwind" fn(&AnyObject, Sel) -> Bool;
            let methods: [(Sel, Answer); 2] =
                [(sel!(canBecomeKeyWindow), can_become_key), (sel!(canBecomeMainWindow), can_become_main)];
            for (selector, answer) in methods {
                // SAFETY: both take nothing and return a BOOL ("B" on arm64 and x86-64 since macOS 11).
                unsafe {
                    let answer = std::mem::transmute::<Answer, Imp>(answer);
                    class_replaceMethod(std::ptr::from_ref(class).cast_mut(), selector, answer, c"B@:".as_ptr());
                }
            }
        }
    }
    mark(window, &NEVER_MAIN);
    if never_key {
        mark(window, &NEVER_KEY);
    }
}

/// Marks a window whose controls look as in a key window.
static KEY_LOOK: u8 = 0;

extern "C-unwind" fn has_key_appearance(this: &AnyObject, _cmd: Sel) -> Bool {
    if is_marked(this, &KEY_LOOK) {
        return Bool::YES;
    }
    let window: &NSWindow = unsafe { &*std::ptr::from_ref(this).cast() };
    match gpui_class(window).and_then(AnyClass::superclass) {
        Some(superclass) => unsafe { objc2::msg_send![super(this, superclass), hasKeyAppearance] },
        None => Bool::NO,
    }
}

/// Makes `window` never take the keyboard, while its controls look as in a key window: the GPUI
/// content over a popover, whose own window has the keyboard. `hasKeyAppearance` is what AppKit
/// asks a window for the look of its controls.
pub fn never_key_with_key_look(window: &NSWindow) {
    static REPLACED: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    restrict(window, true);
    let Some(class) = gpui_class(window) else { return };
    {
        let mut replaced = REPLACED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let address = std::ptr::from_ref(class) as usize;
        if !replaced.contains(&address) {
            replaced.push(address);
            type Answer = extern "C-unwind" fn(&AnyObject, Sel) -> Bool;
            // SAFETY: as in `restrict`.
            unsafe {
                let answer = std::mem::transmute::<Answer, Imp>(has_key_appearance);
                class_replaceMethod(std::ptr::from_ref(class).cast_mut(), sel!(hasKeyAppearance), answer, c"B@:".as_ptr());
            }
        }
    }
    mark(window, &KEY_LOOK);
}
