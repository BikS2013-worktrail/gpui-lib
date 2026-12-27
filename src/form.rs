//! The controls of a window's pages (a grouped form) under the names Trail's Settings pages call. Each is the one
//! control of `controls`, handed on with the colours of a page: a change is made there. What is only a page's is
//! here: its colours by a page's names (`Look`), the rules of its plain lists, its empty state.
//!
//! A page is given no window here, so its controls are drawn as in the key window.

use crate::controls::{self, Ink, Push};
use crate::symbols::{self, Symbol};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::*;
use gpui_kit::component::v_flex;
use gpui_kit::*;

/// SwiftUI's sizes on macOS, and a line of text at one of them.
pub use crate::controls::{BODY, CALLOUT, CAPTION, line, text};

/// The system's monospaced face (SwiftUI's `.monospaced()`, `NSFont.monospacedSystemFont`: SF Mono), by the family
/// name the system itself reports for it; GPUI finds it as it finds the system's own face.
pub const MONO: &str = ".AppleSystemUIFontMonospaced";

/// The colours of a window, light or dark: those of `controls::Ink`, by the names a page uses.
#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    pub window: Hsla,
    /// The box of a section of a grouped form.
    pub group: Hsla,
    /// The line between two rows.
    pub rule: Hsla,
    pub label: Hsla,
    pub secondary: Hsla,
    pub tertiary: Hsla,
    pub field: Hsla,
    pub field_edge: Hsla,
    pub button: Hsla,
    pub accent: Hsla,
    pub red: Hsla,
    pub green: Hsla,
    pub orange: Hsla,
    /// The same colours as the controls take them.
    pub ink: Ink,
}

pub fn look(cx: &App) -> Look {
    let ink = controls::ink_when(true, cx);
    Look { dark: ink.dark, window: ink.window, group: ink.group, rule: ink.rule, label: ink.label, secondary: ink.secondary, tertiary: ink.tertiary, field: ink.field, field_edge: ink.field_edge, button: ink.fill, accent: ink.accent, red: ink.red, green: ink.green, orange: ink.orange, ink }
}

/// An SF Symbol in a square of `size` points.
pub fn sf(name: &'static str, size: f32, color: Hsla) -> AnyElement {
    symbols::symbol(Symbol::new(name, IconName::CircleDashed), size, color)
}

/// A push button; `on` false: disabled.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, look: &Look) -> crate::Seen {
    controls::button(id, label, Push::Plain, on, &look.ink)
}

/// The window's default button (Return): the accent colour when it can be pressed.
pub fn default_button(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, look: &Look) -> crate::Seen {
    controls::button(id, label, Push::Default, on, &look.ink)
}

/// A destructive button of a confirmation: red words.
pub fn danger_button(id: impl Into<ElementId>, label: impl Into<SharedString>, look: &Look) -> crate::Seen {
    controls::danger_button(id, label, &look.ink)
}

/// SwiftUI's `.buttonStyle(.link)`: words in the accent colour.
pub fn link(id: impl Into<ElementId>, label: impl Into<SharedString>, size: f32, look: &Look) -> crate::Seen {
    controls::link(id, label, size, &look.ink)
}

/// A button that is an icon alone (`.buttonStyle(.borderless)`).
pub fn icon_button(id: impl Into<ElementId>, name: &'static str, said: impl Into<SharedString>, on: bool, look: &Look) -> crate::Seen {
    controls::icon_button(id, name, said, on, &look.ink)
}

/// A rounded-border text field around the kit's input, with the focus ring.
pub fn field(state: &Entity<InputState>, id: impl Into<ElementId>, window: &Window, cx: &App, look: &Look) -> Div {
    controls::tall_field(state, id, window, cx, &look.ink)
}

/// A text field without a border (`.textFieldStyle(.plain)`, or a field of a labelled row).
pub fn plain_field(state: &Entity<InputState>, id: impl Into<ElementId>) -> Div {
    controls::plain_field(state, id)
}

/// A page's button in the bar of a Settings window: a symbol over the page's name.
pub fn page_tab(id: impl Into<ElementId>, name: impl Into<SharedString>, symbol: &'static str, width: f32, selected: bool, quiet: bool, look: &Look) -> crate::Seen {
    controls::page_tab(id, name, symbol, width, selected, quiet, &look.ink)
}

/// The header of a section of a grouped form, with the room a page gives it.
pub fn header(title: impl Into<SharedString>, look: &Look) -> Div {
    controls::header(title, &look.ink).pl(px(10.)).pb(px(9.5))
}

/// The box of a section of a grouped form: its rows with a line between them.
pub fn group(rows: Vec<AnyElement>, look: &Look) -> Div {
    controls::group(rows, &look.ink)
}

/// A switch.
pub fn switch(id: impl Into<ElementId>, on: bool, said: impl Into<SharedString>, look: &Look) -> crate::Seen {
    controls::switch(id, on, said, &look.ink)
}

/// A check box alone (what a `Toggle` in a list is on macOS); `said` is what a test reads of it.
pub fn checkbox(id: impl Into<ElementId>, on: bool, said: impl Into<SharedString>, look: &Look) -> crate::Seen {
    div().id(id).test_support().aria_label(said).flex_none().child(controls::tick(on, true, &look.ink))
}

/// A label: a symbol and words (`Label(_, systemImage:)`).
pub fn label(name: &'static str, words: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    controls::label(name, words, size, color)
}

/// SwiftUI's `ContentUnavailableView` in a window: a large symbol, a title, a description and what can be done.
pub fn unavailable(name: &'static str, title: impl Into<SharedString>, description: impl Into<SharedString>, action: Option<AnyElement>, look: &Look) -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .px(px(60.))
        .child(sf(name, 48., look.secondary))
        .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(look.label).child(title.into()))
        .child(text(BODY).text_color(look.secondary).text_center().child(description.into()))
        .children(action.map(|action| div().pt(px(8.)).child(action)))
}

/// The rule between the rows of a plain list of the system (Tools, Prompts, the providers), lighter than a form's.
pub fn list_rule(look: &Look) -> Hsla {
    if look.dark { look.rule } else { rgb(0xE5E5E5).into() }
}

/// The rule under the first section header of such a list.
pub fn head_rule(look: &Look) -> Hsla {
    if look.dark { look.rule } else { rgb(0xCDCDCD).into() }
}

/// The vertical scroll bar macOS shows when a mouse is connected, for a scrolled element of `handle`.
pub fn scrollbar(handle: &ScrollHandle, look: &Look) -> Option<Div> {
    scrollbar_under(handle, 0., look)
}

/// The same for a page that scrolls under the window's bar of `bar` points: the system counts the bar as part of
/// what is seen, so its thumb is longer.
pub fn scrollbar_under(handle: &ScrollHandle, bar: f32, look: &Look) -> Option<Div> {
    controls::scrollbar_of(handle, bar, look.dark)
}
