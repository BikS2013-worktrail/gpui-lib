//! `.help(text)`: the system tool tip on something GPUI draws.
//!
//! The tip is AppKit's own (`NSView.addToolTipRect:owner:userData:` on the view GPUI draws into):
//! its delay, look and placement are the system's. `crate::hint` is an application's own word, drawn.
//!
//! Put [`help`] as a child of a `relative()` element: it covers the element, draws nothing and
//! takes no mouse input.
//!
//! Off macOS there is no such tip of the system on a view GPUI draws: the text is shown as the library's drawn
//! hint (`crate::hint`), after the same wait every hint has.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::SharedString;

#[cfg(target_os = "macos")]
pub use mac::help;
#[cfg(not(target_os = "macos"))]
pub use other::help;

thread_local! {
    /// How many tips exist now, for tests.
    static ADDED: RefCell<HashMap<SharedString, usize>> = RefCell::new(HashMap::new());
}

/// How often a tip with this text was put on a view (for tests).
pub fn help_was_added(text: &str) -> usize {
    ADDED.with(|added| added.borrow().get(text).copied().unwrap_or(0))
}

#[cfg(target_os = "macos")]
mod mac {
    use gpui_kit::{AnyElement, App, Bounds, ElementId, IntoElement, Pixels, SharedString, Styled, Window, canvas};
    use objc2::rc::Retained;
    use objc2_app_kit::NSView;
    use objc2_foundation::NSString;

    use super::ADDED;
    use crate::appkit::{ns_view, view_rect};

    /// One tip on the view: removed when it is dropped.
    struct Tip {
        view: Retained<NSView>,
        tag: isize,
        /// AppKit does not retain a tool tip's owner, whose `description` is the text.
        _owner: Retained<NSString>,
        text: SharedString,
        bounds: Bounds<Pixels>,
    }

    impl Drop for Tip {
        fn drop(&mut self) {
            self.view.removeToolTip(self.tag);
        }
    }

    #[derive(Default)]
    struct HelpState {
        tip: Option<Tip>,
    }

    /// `.help(text)` for the element this is a child of. `id` must be unique in the window.
    pub fn help(id: impl Into<ElementId>, text: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> AnyElement {
        let text = text.into();
        // The state goes, and the tip with it, when the element is not drawn any more.
        let state = window.use_keyed_state(id, cx, |_, _| HelpState::default());
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                // What the scroll view or the window cuts off has no tip.
                let shown = bounds.intersect(&window.content_mask().bounds);
                let same = state.read(cx).tip.as_ref().is_some_and(|tip| tip.bounds == shown && tip.text == text);
                if same {
                    return;
                }
                let tip = (!shown.is_empty()).then(|| ns_view(window)).flatten().map(|view| {
                    let owner = NSString::from_str(&text);
                    let rect = view_rect(&view, shown);
                    let tag = unsafe { view.addToolTipRect_owner_userData(rect, &owner, std::ptr::null_mut()) };
                    ADDED.with(|added| *added.borrow_mut().entry(text.clone()).or_insert(0) += 1);
                    Tip { view, tag, _owner: owner, text: text.clone(), bounds: shown }
                });
                state.update(cx, |state, _| state.tip = tip);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

#[cfg(not(target_os = "macos"))]
mod other {
    use gpui_kit::{AnyElement, App, ElementId, IntoElement, SharedString, Window};

    use super::ADDED;

    /// `.help(text)` for the element this is a child of. `id` must be unique in the window. Counted once for each
    /// drawing, where the Mac counts a tip once for as long as it stays on the view.
    pub fn help(id: impl Into<ElementId>, text: impl Into<SharedString>, _: &mut Window, _: &mut App) -> AnyElement {
        let text = text.into();
        ADDED.with(|added| *added.borrow_mut().entry(text.clone()).or_insert(0) += 1);
        crate::hint::over(id, text).into_any_element()
    }
}
