//! `Tab` and `Shift-Tab` through the fields of a window.
//!
//! GPUI's tab order holds every focus handle with `tab_stop(true)` in the order of drawing; a text
//! field of the kit is one. What AppKit's key view loop does besides is here: a disabled field is
//! passed over, and a field that gets the keyboard has its text selected.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::{App, FocusHandle, InteractiveElement, KeyBinding, WeakFocusHandle, Window};

gpui_kit::actions!(gpui_lib_kept, [FocusNextControl, FocusPrevControl, InsertLineBreak]);

/// The key context of the `Tab` / `Shift-Tab` bindings, on the root element of every window.
pub const CONTROL_KEY_CONTEXT: &str = "GpuiLibControls";
/// The key context of a field that grows: Option-Return is a new line there.
pub(super) const GROWING_KEY_CONTEXT: &str = "GpuiLibGrowingField";

/// Binds `Tab`, `Shift-Tab` and Option-Return.
pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNextControl, Some(CONTROL_KEY_CONTEXT)),
        KeyBinding::new("shift-tab", FocusPrevControl, Some(CONTROL_KEY_CONTEXT)),
        KeyBinding::new("alt-enter", InsertLineBreak, Some(GROWING_KEY_CONTEXT)),
    ]);
}

type GotKeyboard = Rc<dyn Fn(&mut Window, &mut App)>;

/// A field in the tab order.
struct Stop {
    handle: WeakFocusHandle,
    enabled: Rc<Cell<bool>>,
    got_keyboard: GotKeyboard,
}

thread_local! {
    static STOPS: RefCell<Vec<Stop>> = const { RefCell::new(Vec::new()) };
}

/// Puts a field in the list: `got_keyboard` runs when `Tab` lands on it.
pub(super) fn register_stop(handle: &FocusHandle, enabled: Rc<Cell<bool>>, got_keyboard: impl Fn(&mut Window, &mut App) + 'static) {
    STOPS.with(|stops| {
        let mut stops = stops.borrow_mut();
        stops.retain(|stop| stop.handle.upgrade().is_some());
        stops.push(Stop { handle: handle.downgrade(), enabled, got_keyboard: Rc::new(got_keyboard) });
    });
}

fn focused_stop(window: &Window) -> Option<(bool, GotKeyboard)> {
    STOPS.with(|stops| {
        stops.borrow().iter().find_map(|stop| {
            stop.handle.upgrade()?.is_focused(window).then(|| (stop.enabled.get(), stop.got_keyboard.clone()))
        })
    })
}

/// Steps through the tab order until it lands on something that can have the keyboard.
fn step(window: &mut Window, cx: &mut App, advance: impl Fn(&mut Window, &mut App)) {
    let most = STOPS.with(|stops| stops.borrow().len()) + 1;
    for _ in 0..most {
        advance(window, cx);
        match focused_stop(window) {
            Some((true, got_keyboard)) => {
                got_keyboard(window, cx);
                return;
            }
            Some((false, _)) => {}
            None => return,
        }
    }
}

/// Moves the keyboard to the next field of the window (the handler of [`FocusNextControl`]).
pub fn focus_next_control(window: &mut Window, cx: &mut App) {
    step(window, cx, |window, cx| window.focus_next(cx));
}

/// Moves the keyboard to the previous one (the handler of [`FocusPrevControl`]).
pub fn focus_prev_control(window: &mut Window, cx: &mut App) {
    step(window, cx, |window, cx| window.focus_prev(cx));
}

/// Registers the two traversal actions on a view's root element.
pub fn with_focus_traversal<E: InteractiveElement>(element: E) -> E {
    element
        .key_context(CONTROL_KEY_CONTEXT)
        .on_action(|_: &FocusNextControl, window, cx| focus_next_control(window, cx))
        .on_action(|_: &FocusPrevControl, window, cx| focus_prev_control(window, cx))
}
