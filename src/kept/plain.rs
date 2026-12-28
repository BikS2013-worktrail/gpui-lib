//! `.buttonStyle(.plain)`: SwiftUI's plain button on macOS, a label that can be pressed.
//!
//! Measured on macOS 27.3.1 (in light and dark appearance):
//!
//! - the plain style draws the label and nothing else: no background, no hover effect, no focus
//!   ring unless Full Keyboard Access is on;
//! - while the mouse button is down inside the label, every layer of the label is drawn paler, and
//!   paler still when the button is disabled (`controls::PLAIN_PRESSED`, `PLAIN_DISABLED`). It is not a
//!   group opacity: each fill, stroke, shadow and glyph gets the factor on its own, so overlapping
//!   translucent layers stay as visible as they would be when drawn separately;
//! - moving the pointer out of the label with the button held ends the pressed look, and releasing
//!   outside does not fire the action; releasing inside does.
//!
//! Not built: keyboard activation. A SwiftUI plain button takes the keyboard focus only when
//! "Keyboard navigation" is on in System Settings (then Space presses it and a focus ring is drawn).
//!
//! The label is therefore built by a closure that receives the state and applies its factor
//! ([`PlainButtonState::dim`]) to every colour it uses.

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, DispatchPhase, ElementId, InteractiveElement, IntoElement, MouseButton,
    MouseMoveEvent, ParentElement, RenderOnce, StatefulInteractiveElement, Styled, Window, canvas, div,
};

use crate::controls;

/// What the plain button shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainButtonState {
    Normal,
    Pressed,
    Disabled,
}

impl PlainButtonState {
    /// The factor on the opacity of every layer of the label.
    pub fn dim(self) -> f32 {
        match self {
            PlainButtonState::Normal => 1.0,
            PlainButtonState::Pressed => controls::PLAIN_PRESSED,
            PlainButtonState::Disabled => controls::PLAIN_DISABLED,
        }
    }
}

#[derive(Default)]
struct PressState {
    /// The left mouse button went down on the label and is still held.
    pressed: bool,
    /// The pointer is over the label (followed only while `pressed`).
    inside: bool,
}

/// `Button(action:) { label }.buttonStyle(.plain)`.
#[derive(IntoElement)]
pub struct PlainButton {
    id: ElementId,
    disabled: bool,
    forced: Option<PlainButtonState>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    label: Box<dyn FnOnce(PlainButtonState, &mut Window, &mut App) -> AnyElement>,
    accessibility_label: Option<gpui_kit::SharedString>,
}

impl PlainButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl FnOnce(PlainButtonState, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        PlainButton { id: id.into(), disabled: false, forced: None, on_click: None, label: Box::new(label), accessibility_label: None }
    }

    /// `.accessibilityLabel(_:)`.
    pub fn accessibility_label(mut self, label: impl Into<gpui_kit::SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// `.disabled(_:)`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The button's action.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Show this state whatever the mouse does (for pictures).
    pub fn force_state(mut self, state: Option<PlainButtonState>) -> Self {
        self.forced = state;
        self
    }
}

impl RenderOnce for PlainButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let press = window.use_keyed_state(self.id.clone(), cx, |_, _| PressState::default());
        let enabled = !self.disabled && self.forced != Some(PlainButtonState::Disabled);
        // A button that is disabled while it is held forgets the press: it must not come back
        // pressed when it is enabled again.
        if !enabled && press.read(cx).pressed {
            press.update(cx, |state, _| state.pressed = false);
        }
        let state = match self.forced {
            Some(state) => state,
            None if self.disabled => PlainButtonState::Disabled,
            None => {
                let press = press.read(cx);
                if press.pressed && press.inside { PlainButtonState::Pressed } else { PlainButtonState::Normal }
            }
        };
        let label = (self.label)(state, window, cx);
        let held = enabled && press.read(cx).pressed;
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .when_some(self.accessibility_label, |this, name| this.role(gpui_kit::accesskit::Role::Button).aria_label(name))
            .child(label)
            // While the button is held, follow the pointer everywhere in the window: GPUI reports no
            // hover to an element with a pending click, so `on_hover` cannot tell whether the
            // pointer is still inside the label.
            .when(held, |this| {
                let tracking = press.clone();
                this.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let tracking = tracking.clone();
                            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                                if phase != DispatchPhase::Bubble {
                                    return;
                                }
                                let inside = bounds.contains(&event.position);
                                if tracking.read(cx).inside != inside {
                                    tracking.update(cx, |state, cx| {
                                        state.inside = inside;
                                        cx.notify();
                                    });
                                }
                            });
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            })
            .when(enabled, |this| {
                let down = press.clone();
                let up = press.clone();
                this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    down.update(cx, |state, cx| {
                        state.pressed = true;
                        state.inside = true;
                        cx.notify();
                    });
                })
                .on_mouse_up(MouseButton::Left, {
                    let up = up.clone();
                    move |_, _, cx| {
                        up.update(cx, |state, cx| {
                            state.pressed = false;
                            cx.notify();
                        });
                    }
                })
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                    up.update(cx, |state, cx| {
                        state.pressed = false;
                        cx.notify();
                    });
                })
                .when_some(self.on_click, |this, handler| this.on_click(handler))
            })
    }
}
