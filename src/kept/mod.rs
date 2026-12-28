//! The controls as objects that a window keeps: each knows its value, tells what the user did with it, and is brought
//! in step with a model in every drawing.
//!
//! `crate::controls` draws one control as it is told: its value, whether it is enabled, the colours. That is enough for
//! a window that keeps the values itself. Here is what an application with models needs besides, and what AppKit's own
//! controls gave it:
//!
//! - what the user did is told one turn of GPUI's executor later, never from inside an event or a drawing;
//! - a field does not lose what is typed while the model is behind (`TextField::follow`), ends its editing with Return
//!   and Escape, and is found by other programs through Accessibility;
//! - `Tab` passes over what is disabled and selects the text it lands on;
//! - a control has the system's tool tip, a pop-up the system's menu;
//! - each control says its size before it is drawn, for a window laid out by measured places.
//!
//! Call [`init`] once at start, before the windows are opened.
//!
//! | module | what |
//! |---|---|
//! | `buttons` | push buttons with a title, a symbol or both; toggles |
//! | `values` | switch, check box, pop-up and pull-down, segmented, stepper, spinner, progress bar |
//! | `fields` | text field, secure field, growing field, text editor |
//! | `focus` | `Tab` and `Shift-Tab` through the fields |
//! | `plain` | the plain button: a label of any content that can be pressed |
//! | `scroll` | the scroll bars |
//! | `menu` | the system's menu of lines that carry what they run |
//! | `tip` | the system's tool tip on anything drawn |
//! | `text` | text that can be selected and copied, AppKit's own label; macOS only |
//! | `popover` | the system's popover with GPUI content; macOS only |
//! | `accessibility` | the field with the keyboard, found by other programs and by a dictation |

#[cfg(target_os = "macos")]
mod accessibility;
mod buttons;
mod fields;
mod focus;
pub mod menu;
mod plain;
#[cfg(target_os = "macos")]
mod popover;
mod scroll;
#[cfg(target_os = "macos")]
mod text;
mod tip;
mod values;

pub use buttons::*;
pub use fields::*;
pub use focus::*;
pub use plain::*;
#[cfg(target_os = "macos")]
pub use popover::*;
pub use scroll::*;
#[cfg(target_os = "macos")]
pub use text::*;
pub use tip::*;
pub use values::*;

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, Div, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Styled, Window, div, px,
};
use crate::controls::{self, Ink};

/// The height of a push button, a pop-up button, a segmented control and a text field.
pub const CONTROL_HEIGHT: f32 = controls::HEIGHT;
/// The height of the small ones (`.controlSize(.small)`).
pub const SMALL_CONTROL_HEIGHT: f32 = controls::SMALL_HEIGHT;

/// How far the focus ring of a field reaches past it: what cuts its content off leaves so much room.
pub const FOCUS_RING: f32 = controls::FIELD_RING;

thread_local!(static INK: Cell<Option<fn(&Window) -> Ink>> = const { Cell::new(None) });

/// Call once at start, before the windows are opened. `ink`: the colours for the controls of a window; the application
/// knows whether its windows follow the system's appearance or a setting of its own (`controls::ink_of`,
/// [`Ink::clear`] for controls on grounds of more than one colour). It is asked in every drawing.
pub fn init(ink: fn(&Window) -> Ink, cx: &mut App) {
    INK.set(Some(ink));
    focus::bind_keys(cx);
    #[cfg(not(target_os = "macos"))]
    menu::hear(cx);
}

/// The colours for the controls of this window, as the application gave them to [`init`].
pub fn control_ink(window: &Window) -> Ink {
    INK.get().expect("gpui_lib::kept::init is called before the first window is drawn")(window)
}

/// Runs `work` with the window on a later turn of GPUI's executor.
fn later(window: AnyWindowHandle, cx: &mut App, work: impl FnOnce(&mut Window, &mut App) + 'static) {
    cx.spawn(async move |cx| {
        // The window may be gone by then: nobody is left to tell.
        let _ = cx.update(|cx| window.update(cx, |_, window, cx| work(window, cx)));
    })
    .detach();
}

/// An id no other control has.
fn next_id() -> ElementId {
    thread_local!(static NEXT: Cell<u64> = const { Cell::new(0) });
    ElementId::NamedInteger("control".into(), NEXT.with(|next| next.replace(next.get() + 1)))
}

/// What every control has.
struct Common {
    id: ElementId,
    window: AnyWindowHandle,
    enabled: Rc<Cell<bool>>,
    tooltip: std::cell::RefCell<Option<SharedString>>,
}

impl Common {
    fn new(window: &Window) -> Self {
        Common { id: next_id(), window: window.window_handle(), enabled: Rc::new(Cell::new(true)), tooltip: Default::default() }
    }

    /// `.help(text)`.
    fn set_tooltip(&self, text: Option<&str>) {
        let mut tooltip = self.tooltip.borrow_mut();
        if tooltip.as_deref() != text {
            *tooltip = text.map(|text| text.to_string().into());
        }
    }

    /// The tool tip, a layer over the control.
    fn tip(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let text = self.tooltip.borrow().clone()?;
        Some(help((self.id.clone(), "tip"), text, window, cx))
    }

    /// The place of the control: `width` by `height` points, the control in it and its tool tip. A
    /// press on a control does not take the keyboard from the field that has it, and is not a press
    /// on what the control stands on (as for an AppKit control without "Keyboard navigation").
    fn place(&self, width: f32, height: f32, control: impl IntoElement, window: &mut Window, cx: &mut App) -> Div {
        let tip = self.tip(window, cx);
        div().relative().flex_none().w(px(width)).h(px(height)).child(
            div()
                .id(self.id.clone())
                .relative()
                .size_full()
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .child(control)
                .children(tip),
        )
    }
}
