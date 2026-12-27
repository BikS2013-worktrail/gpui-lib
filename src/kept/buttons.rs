//! Push buttons: `Button`, `Button { Label(_, systemImage:) }`, `Toggle(…).toggleStyle(.button)`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::{App, Div, Rgba, SharedString, StatefulInteractiveElement, Window};
use crate::controls::{self, Face};

use super::{Common, control_ink, later};

/// The label of a button: SwiftUI's `Text`, `Image` or `Label`.
#[derive(Clone, Debug, PartialEq)]
pub struct ButtonLabel {
    pub title: Option<SharedString>,
    pub symbol: Option<&'static str>,
    /// The width the title gets when the row is too narrow for it (`None`: its own).
    pub title_width: Option<f32>,
    /// `.frame(minWidth:)` around the label.
    pub min_width: f32,
}

impl ButtonLabel {
    pub fn text(title: impl Into<SharedString>) -> Self {
        ButtonLabel { title: Some(title.into()), symbol: None, title_width: None, min_width: 0.0 }
    }

    pub fn symbol(symbol: &'static str) -> Self {
        ButtonLabel { title: None, symbol: Some(symbol), title_width: None, min_width: 0.0 }
    }

    pub fn label(title: impl Into<SharedString>, symbol: &'static str) -> Self {
        ButtonLabel { title: Some(title.into()), symbol: Some(symbol), title_width: None, min_width: 0.0 }
    }

    pub fn title_width(mut self, width: Option<f32>) -> Self {
        self.title_width = width;
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// The width of the title alone in a button of this size.
    pub fn own_title_width(&self, small: bool, window: &Window) -> f32 {
        self.title.as_ref().map_or(0.0, |title| button_title_width(title, small, window))
    }
}

/// The width of a title in a button of this size.
pub fn button_title_width(title: &str, small: bool, window: &Window) -> f32 {
    controls::words_width(title, if small { controls::SUBHEADLINE } else { controls::BODY }, window)
}

/// The size of a button with this label.
pub fn button_size(label: &ButtonLabel, small: bool, window: &Window) -> (f32, f32) {
    let words = label.title.as_ref().map(|_| label.title_width.unwrap_or_else(|| label.own_title_width(small, window)));
    let size = controls::push_size(label.symbol, words, small);
    let least = controls::push_size(None, Some(label.min_width), small);
    (f32::from(size.width.max(least.width)), f32::from(size.height))
}

/// What fills a button.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ButtonTint {
    #[default]
    None,
    /// `.keyboardShortcut(.defaultAction)`: the accent colour in the key window. Return itself is a
    /// key of the window's root.
    Default,
    /// `.buttonStyle(.borderedProminent)` with `.tint(color)`.
    Prominent(Rgba),
}

type Action = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A push button; give it its label in `element`.
pub struct LabelledButton {
    common: Common,
    small: bool,
    tint: Cell<ButtonTint>,
    /// What VoiceOver reads when it is not the title.
    name: RefCell<Option<SharedString>>,
    /// Of a button that stays pressed: whether it is on.
    on: Option<Rc<Cell<bool>>>,
    action: Action,
}

/// `Button`; `small`: `.controlSize(.small)`.
pub fn labelled_button(small: bool, window: &Window, on_click: impl Fn(&mut Window, &mut App) + 'static) -> LabelledButton {
    LabelledButton {
        common: Common::new(window),
        small,
        tint: Cell::default(),
        name: RefCell::default(),
        on: None,
        action: Rc::new(move |_, window, cx| on_click(window, cx)),
    }
}

/// A button that stays pressed: `Toggle(…).toggleStyle(.button)`. `on_change` gets the new state.
pub fn labelled_toggle(small: bool, window: &Window, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> LabelledButton {
    LabelledButton {
        common: Common::new(window),
        small,
        tint: Cell::default(),
        name: RefCell::default(),
        on: Some(Rc::default()),
        action: Rc::new(on_change),
    }
}

impl LabelledButton {
    pub fn is_small(&self) -> bool {
        self.small
    }

    /// The size of the button with this label.
    pub fn layout_size(&self, label: &ButtonLabel, window: &Window) -> (f32, f32) {
        button_size(label, self.small, window)
    }

    pub fn set_tint(&self, tint: ButtonTint) {
        self.tint.set(tint);
    }

    pub fn set_tooltip(&self, text: Option<&str>) {
        self.common.set_tooltip(text);
    }

    /// The name VoiceOver reads for a button that shows only its symbol.
    pub fn set_name(&self, name: &str) {
        *self.name.borrow_mut() = Some(name.to_string().into());
    }

    /// The state of a toggle, from the model.
    pub fn set_checked(&self, on: bool) {
        if let Some(state) = &self.on {
            state.set(on);
        }
    }

    /// Whether it answered to a click at the last drawing.
    pub fn is_enabled(&self) -> bool {
        self.common.enabled.get()
    }

    fn press(&self) -> impl Fn(&mut Window, &mut App) + 'static {
        let (handle, on, action) = (self.common.window, self.on.clone(), self.action.clone());
        move |window, cx| {
            // A toggle shows its new state at once.
            let now = on.as_ref().is_some_and(|on| !on.replace(!on.get()));
            window.refresh();
            let action = action.clone();
            later(handle, cx, move |window, cx| action(now, window, cx));
        }
    }

    /// Presses the button as a click does: for probes and tests, which send no mouse events.
    pub fn perform_click(&self, cx: &mut App) {
        if self.is_enabled() {
            let press = self.press();
            later(self.common.window, cx, move |window, cx| press(window, cx));
        }
    }

    pub fn element(&self, label: ButtonLabel, enabled: bool, window: &mut Window, cx: &mut App) -> Div {
        self.common.enabled.set(enabled);
        let (width, height) = self.layout_size(&label, window);
        let face = match self.tint.get() {
            _ if self.on.as_ref().is_some_and(|on| on.get()) => Face::On,
            ButtonTint::None => Face::Plain,
            ButtonTint::Default => Face::Default,
            ButtonTint::Prominent(color) => Face::Tint(color.into()),
        };
        let name = self.name.borrow().clone();
        let mut button = controls::push_button("button", label.symbol, label.title, name, width, self.small, face, enabled, &control_ink(window));
        if enabled {
            let press = self.press();
            button = button.on_click(move |_, window, cx| press(window, cx));
        }
        self.common.place(width, height, button, window, cx)
    }
}
