//! `.buttonStyle(.borderless)` for a label of any content (a framed image, a
//! label with its own colour, a row), and the menu `Picker` SwiftUI draws inside a `.buttonStyle(.borderless)`
//! container: the chosen option's text and the up-down chevrons, no bezel.
//!
//! Secondary at
//! rest, primary while pressed, tertiary when disabled, no hover state.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, ElementId, Entity, Hsla, IntoElement, MouseButton, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, prelude::*, px,
};
use crate::controls::{self, BODY, line};
use crate::kept::menu::{Menu, MenuAnchor, MenuItem, show_menu};
use crate::symbols::{self, Weight};

/// The colours of a borderless button, on whatever it stands.
fn ink(window: &Window, cx: &App) -> controls::Ink {
    controls::ink(window, cx).clear()
}

/// What a borderless button looks like now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderlessLook {
    Rest,
    Pressed,
    Disabled,
}

impl BorderlessLook {
    /// The label's colour where the label does not set its own.
    pub fn color(self, window: &Window, cx: &App) -> Hsla {
        let ink = ink(window, cx);
        match self {
            BorderlessLook::Rest => ink.secondary,
            BorderlessLook::Pressed => ink.label,
            BorderlessLook::Disabled => ink.tertiary,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type LabelBuilder = Box<dyn FnOnce(BorderlessLook, &mut Window, &mut App) -> AnyElement>;

/// `Button { action } label: { label }.buttonStyle(.borderless)`.
#[derive(IntoElement)]
pub struct Borderless {
    id: ElementId,
    disabled: bool,
    help: Option<SharedString>,
    on_click: Option<ClickHandler>,
    label: LabelBuilder,
}

/// A borderless button whose label is built by `label` for the look in
/// effect; the label inherits the look's colour.
pub fn borderless<E: IntoElement>(
    id: impl Into<ElementId>,
    label: impl FnOnce(BorderlessLook, &mut Window, &mut App) -> E + 'static,
) -> Borderless {
    Borderless {
        id: id.into(),
        disabled: false,
        help: None,
        on_click: None,
        label: Box::new(move |look, window, cx| label(look, window, cx).into_any_element()),
    }
}

impl Borderless {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

fn pressed_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<bool> {
    window.use_keyed_state(ElementId::NamedChild(Arc::new(id.clone()), "pressed".into()), cx, |_, _| false)
}

impl RenderOnce for Borderless {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pressed = pressed_state(&self.id, window, cx);
        let look = if self.disabled {
            BorderlessLook::Disabled
        } else if *pressed.read(cx) {
            BorderlessLook::Pressed
        } else {
            BorderlessLook::Rest
        };
        let label = (self.label)(look, window, cx);
        let mut element =
            div().id(self.id.clone()).flex_none().flex().items_center().text_color(look.color(window, cx)).child(label);
        if !self.disabled {
            let (down, up, out) = (pressed.clone(), pressed.clone(), pressed);
            let set = |state: Entity<bool>, value: bool| {
                move |cx: &mut App| {
                    state.update(cx, |pressed, cx| {
                        if *pressed != value {
                            *pressed = value;
                            cx.notify();
                        }
                    })
                }
            };
            let (down, up, out) = (set(down, true), set(up, false), set(out, false));
            element = element
                .on_mouse_down(MouseButton::Left, move |_, _, cx| down(cx))
                .on_mouse_up(MouseButton::Left, move |_, _, cx| up(cx))
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| out(cx));
            if let Some(handler) = self.on_click {
                // (GPUI reports a click of any mouse button.)
                element = element.on_click(move |event, window, cx| {
                    if event.standard_click() {
                        handler(event, window, cx)
                    }
                });
            }
        }
        element.when_some(self.help, |this, help| crate::hint::hint(this, help))
    }
}

/// A menu `Picker` with its label hidden under `.buttonStyle(.borderless)`:
/// the chosen option and `chevron.up.chevron.down`, hugging its content. A
/// click opens the native menu with the chosen item over the control.
#[derive(IntoElement)]
pub struct BorderlessPicker {
    id: ElementId,
    options: Vec<SharedString>,
    selected: Option<usize>,
    size: f32,
    help: Option<SharedString>,
    on_change: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl BorderlessPicker {
    pub fn new<S: Into<SharedString>>(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = S>,
        selected: Option<usize>,
    ) -> Self {
        BorderlessPicker {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected,
            size: BODY,
            help: None,
            on_change: None,
        }
    }

    /// The point size of the words.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for BorderlessPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = self.selected.and_then(|ix| self.options.get(ix)).cloned().unwrap_or_default();
        let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
        let bounds_for_canvas = bounds.clone();
        let (options, selected, handler) = (self.options, self.selected, self.on_change);
        let color = ink(window, cx).label;
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(BORDERLESS_PICKER_GAP))
            .text_size(px(self.size))
            .line_height(px(line(self.size)))
            .text_color(color)
            .whitespace_nowrap()
            .child(canvas(move |bounds, _, _| bounds_for_canvas.set(bounds), |_, _, _, _| {}).absolute().size_full())
            .child(title)
            .child(
                symbols::sf(symbols::named("chevron.up.chevron.down"), BORDERLESS_PICKER_CHEVRON, Weight::Semibold, color),
            )
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let mut menu = Menu::new();
                for (ix, option) in options.iter().enumerate() {
                    let handler = handler.clone();
                    menu = menu.item(MenuItem::new(option.clone()).checked(Some(ix) == selected).on_select(move |window, cx| {
                        if let Some(handler) = &handler {
                            handler(&ix, window, cx);
                        }
                    }));
                }
                let bounds = bounds.get();
                let anchor = match selected {
                    Some(selected) => MenuAnchor::PopUp { bounds, selected },
                    None => MenuAnchor::PullDown { bounds },
                };
                show_menu(menu, anchor, window, cx);
            })
            .when_some(self.help, |this, help| crate::hint::hint(this, help))
    }
}

/// Between the option's text and the chevrons, and the chevrons' point
/// size (measured on SwiftUI's).
const BORDERLESS_PICKER_GAP: f32 = 3.;
const BORDERLESS_PICKER_CHEVRON: f32 = 10.;
