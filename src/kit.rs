//! The controls under the names Fixer's screens call: the push button, the prominent one, the switch, the check
//! box, the pop-up button, the segmented control, the text field's frame, a grouped form's box and rows, a sheet over
//! the window and the alert card. Each is the one control of `controls`, handed on: a change is made there. What is
//! only Fixer's is here: a few pieces `controls` has no like of (`flat_popup`, `row`, `capsule`, `divider`, the
//! system's colours by SwiftUI's names) and `Splits`, the dragged lines between panes.
//!
//! Until 2026-12-27 these were the look before macOS 26, measured in pictures of the Swift Fixer; that drawing is
//! `docs/reference/kit-before-macos26.rs.txt`. They are given no window, so they are drawn as in the key window.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::*;

/// The controls themselves, for what Fixer's screens need beyond the names below: `kit::controls::button_with`,
/// `search_field`, `area_frame`, `radio`, `stepper`, `bar_toggle`, `capsule` … with `kit::ink(cx)` for their colours.
pub use crate::controls;
use crate::controls::{Answer, Ink, Push};
use crate::looks::system;
use crate::symbols::{Symbol, Weight, sf};

/// An SF Symbol by its name (elsewhere a plain circle stands for it).
pub fn sym(name: &'static str) -> Symbol {
    Symbol::new(name, gpui_kit::assets::IconName::Circle)
}

pub fn accent(cx: &App) -> Hsla {
    crate::symbols::accent(cx.theme().blue)
}

/// The colours of the controls, as in the key window.
pub fn ink(cx: &App) -> Ink {
    controls::ink_when(true, cx)
}

/// The system's colours by SwiftUI's names (light appearance values of macOS).
pub mod color {
    use gpui_kit::*;

    pub fn red() -> Hsla {
        rgb(0xff3b30).into()
    }
    pub fn orange() -> Hsla {
        rgb(0xff9500).into()
    }
    pub fn green() -> Hsla {
        rgb(0x28cd41).into()
    }
    pub fn teal() -> Hsla {
        rgb(0x59adc4).into()
    }
    pub fn blue() -> Hsla {
        rgb(0x007aff).into()
    }
    pub fn indigo() -> Hsla {
        rgb(0x5856d6).into()
    }
    pub fn purple() -> Hsla {
        rgb(0xaf52de).into()
    }
    pub fn gray() -> Hsla {
        rgb(0x8e8e93).into()
    }
}

/// The title bar's behaviour for a strip of a window that draws its own: drag moves, double-click zooms.
pub fn drags<E: InteractiveElement>(element: E) -> E {
    element.on_mouse_down(MouseButton::Left, |event, window, _| {
        if window.default_prevented() {
        } else if event.click_count == 2 {
            window.titlebar_double_click()
        } else {
            window.start_window_move()
        }
    })
}

/// A page's button in the bar of a Settings window: a symbol over the page's name, the chosen one in the accent
/// colour. `front`: the window is the key one.
pub fn page_tab(id: impl Into<ElementId>, name: impl Into<SharedString>, symbol: &'static str, width: f32, selected: bool, front: bool, cx: &App) -> crate::Seen {
    let ink = ink(cx);
    controls::page_tab(id, name, symbol, width, selected, !front && !ink.dark, &ink)
}

/// A push button (`Button`, the default style) without its words.
pub fn push(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    controls::button_shell(id, Push::Plain, true, &ink(cx)).gap(px(4.))
}

/// A push button with its words.
pub fn push_text(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    push(id, cx).child(label.into())
}

/// A small push button (`.controlSize(.small)`): 20 points high, 11 point words.
pub fn push_small(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    push(id, cx).h(px(20.)).px(px(9.)).rounded(px(5.)).text_size(px(11.)).child(label.into())
}

/// A prominent button (`.borderedProminent`, or the default action of a sheet): filled with `tint`.
pub fn prominent(id: impl Into<ElementId>, label: impl Into<SharedString>, tint: Hsla, enabled: bool, cx: &App) -> Stateful<Div> {
    controls::tinted_shell(id, tint, enabled, &ink(cx)).gap(px(4.)).child(label.into())
}

/// A disabled look for a control that cannot be used now.
pub fn dimmed<E: Styled>(element: E, off: bool) -> E {
    if off { element.opacity(0.4) } else { element }
}

/// The switch of a grouped form's `Toggle`.
pub fn switch(id: impl Into<ElementId>, on: bool, cx: &App) -> Stateful<Div> {
    controls::switch_shell(id, on, &ink(cx))
}

/// A check box (`Toggle` outside a form).
pub fn checkbox(id: impl Into<ElementId>, on: bool, cx: &App) -> Stateful<Div> {
    div().id(id).flex_none().child(controls::tick(on, true, &ink(cx)))
}

/// A pop-up button (`Picker` in a form, `Menu`): its words and the two small arrows.
pub fn popup(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let ink = ink(cx);
    controls::popup_shell(id, &ink).child(div().truncate().child(label.into())).child(controls::popup_arrows("chevron.up.chevron.down", &ink))
}

/// A button that pulls a menu down (`Menu` with a bordered label): its words and one arrow. macOS 26 draws it the
/// same in the window in front and behind, so `active` changes nothing now.
pub fn pulldown(id: impl Into<ElementId>, label: impl IntoElement, active: bool, cx: &App) -> Stateful<Div> {
    let _ = active;
    let ink = ink(cx);
    controls::popup_shell(id, &ink).child(label).child(controls::popup_arrows("chevron.down", &ink))
}

/// A `Picker` or `Menu` inside a grouped form of a sheet: no frame, its words and its arrows in a grey square.
pub fn flat_popup(id: impl Into<ElementId>, label: impl Into<SharedString>, two_arrows: bool, cx: &App) -> Stateful<Div> {
    let ink = ink(cx);
    div()
        .id(id)
        .h(px(20.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.))
        .text_size(px(13.))
        .text_color(ink.label)
        .child(div().truncate().child(label.into()))
        .child(div().size(px(16.)).flex_none().rounded(px(4.)).bg(ink.fill).flex().items_center().justify_center().child(sf(sym(if two_arrows { "chevron.up.chevron.down" } else { "chevron.down" }), 9., Weight::Bold, ink.label)))
}

/// The box of a section in a sheet's grouped form.
pub fn sheet_group(rows: Vec<AnyElement>, cx: &App) -> Div {
    group(rows, cx)
}

/// A button of a two-button confirmation: a capsule, half the card wide; a destructive one pale red with red words.
pub fn pill_button(id: impl Into<ElementId>, label: impl Into<SharedString>, destructive: bool, cx: &App) -> Stateful<Div> {
    let ink = ink(cx);
    let made = controls::answer_shell(id, label, Answer::Plain, &ink).flex_1();
    if destructive { made.bg(controls::pale_red(&ink)).text_color(ink.red) } else { made }
}

/// The default button of a two-button alert: a capsule filled with the accent, white words.
pub fn pill_primary(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    controls::answer_shell(id, label, Answer::Default, &ink(cx)).flex_1()
}

/// A confirmation with two buttons (`confirmationDialog`): the buttons side by side, Cancel first.
pub fn confirm_card(title: impl Into<SharedString>, message: Option<SharedString>, cancel: AnyElement, action: AnyElement, cx: &App) -> Div {
    controls::alert_shell(title, message.map(|words| words.to_string()), Vec::new(), div().w_full().pt(px(15.)).flex().gap(px(6.)).child(cancel).child(action), &ink(cx))
}

/// An alert that asks for a line of text (`.alert` with a `TextField` and two buttons): the field with the focus
/// ring round it, Cancel and the default button side by side.
pub fn field_card(title: impl Into<SharedString>, message: Option<SharedString>, state: &Entity<InputState>, cancel: AnyElement, action: AnyElement, cx: &App) -> Div {
    let ink = ink(cx);
    let asked = controls::field_frame(true, &ink).px(px(6.)).child(Input::new(state).appearance(false).px_0().py_0().text_size(px(13.))).into_any_element();
    controls::alert_shell(title, message.map(|words| words.to_string()), vec![asked], div().w_full().pt(px(15.)).flex().gap(px(6.)).child(cancel).child(action), &ink)
}

/// The frame of a text field with its input.
pub fn field(state: &Entity<InputState>, cx: &App) -> Div {
    controls::field_frame(false, &ink(cx)).px(px(6.)).child(Input::new(state).appearance(false).px_0().py_0().text_size(px(13.)))
}

/// A text field of a grouped form: no frame, its words at the right (`TextField` in `Form`, `.grouped`).
pub fn bare_field(state: &Entity<InputState>) -> Div {
    div().h(px(18.)).flex_1().min_w_0().flex().items_center().child(Input::new(state).appearance(false).px_0().py_0().text_size(px(13.)))
}

/// One part of a segmented control; `segmented` puts them together.
pub fn segment(id: impl Into<ElementId>, label: impl Into<SharedString>, chosen: bool, cx: &App) -> Stateful<Div> {
    controls::segment_shell(id, label, chosen, &ink(cx)).flex_1().px_0()
}

/// A segmented control (`Picker`, `.segmented`) `width` points wide.
pub fn segmented(width: f32, segments: Vec<Stateful<Div>>, cx: &App) -> Div {
    controls::segment_track(&ink(cx)).w(px(width)).flex().items_center().children(segments)
}

/// The box of a grouped form's section: its rows with lines between them.
pub fn group(rows: Vec<AnyElement>, cx: &App) -> Div {
    controls::group(rows, &ink(cx)).w_full()
}

/// A row of a grouped form: its label at the left, its control at the right.
pub fn row(label: impl IntoElement, control: impl IntoElement) -> Div {
    div().w_full().min_h(px(36.)).py(px(8.)).flex().items_center().justify_between().gap(px(8.)).text_size(px(13.)).child(div().flex_none().child(label)).child(div().flex().flex_1().min_w_0().justify_end().items_center().gap(px(8.)).child(control))
}

/// A section's heading over its box (`Section("…")` in a grouped form), with the room Fixer's forms give it.
pub fn heading(words: impl Into<SharedString>, cx: &App) -> Div {
    controls::header(words, &ink(cx)).px(px(10.)).pt(px(6.))
}

/// A label with its symbol before it (`Label(_, systemImage:)`).
pub fn label(symbol: &'static str, words: impl Into<SharedString>, ink: Hsla, tint: Hsla) -> Div {
    div().flex().items_center().gap(px(6.)).text_color(ink).child(crate::symbols::framed(sym(symbol), 13., Weight::Regular, tint, 18.)).child(div().min_w_0().child(words.into()))
}

/// The window dimmed, with a card standing over it in its middle. macOS 26 shows a sheet in the middle too, so
/// `middle` changes nothing now (before it, a sheet came down from the window's top).
pub fn shade(card: impl IntoElement, middle: bool) -> Div {
    let _ = middle;
    div().absolute().top_0().left_0().size_full().occlude().bg(black().opacity(0.2)).flex().flex_col().items_center().justify_center().child(card)
}

/// The card of a sheet: `width` points wide; what it holds and the room round it are the caller's.
pub fn sheet_card(width: f32, cx: &App) -> Div {
    controls::card_shell(width, &ink(cx)).flex_none()
}

/// A button of an alert: a capsule as wide as the card; the first is the default (the accent colour); a
/// destructive one that is not the default has red words.
pub fn alert_button(id: impl Into<ElementId>, label: impl Into<SharedString>, primary: bool, destructive: bool, cx: &App) -> Stateful<Div> {
    let ink = ink(cx);
    let made = controls::answer_shell(id, label, if primary { Answer::Default } else { Answer::Plain }, &ink);
    if destructive && !primary { made.text_color(ink.red) } else { made }
}

/// The alert's card: its title in bold, its buttons one under the other.
pub fn alert_card(title: impl Into<SharedString>, message: Option<SharedString>, buttons: Vec<AnyElement>, cx: &App) -> Div {
    controls::alert_shell(title, message.map(|words| words.to_string()), Vec::new(), div().w_full().pt(px(15.)).flex().flex_col().gap(px(4.)).children(buttons), &ink(cx))
}

/// A capsule with a few words (a category, a state).
pub fn capsule(words: impl Into<SharedString>, fill: Hsla) -> Div {
    div().px(px(6.)).py(px(2.)).rounded_full().bg(fill).text_size(px(10.)).child(words.into())
}


/// A thin line across (`Divider()`).
pub fn divider(cx: &App) -> Div {
    div().w_full().h(px(1.)).flex_none().bg(system::separator(cx))
}

/// The small spinner (`ProgressView().controlSize(.small)`).
pub fn spinner() -> impl IntoElement {
    use gpui_kit::component::Sizable as _;
    gpui_kit::component::spinner::Spinner::new().small()
}

/// Opens a link in the system's browser, or a file in its application (`NSWorkspace.shared.open`).
pub fn open_url(url: &str, cx: &mut App) {
    cx.open_url(url);
}

/// The lines between a window's panes that the user drags (a split view's dividers): which line is held and how
/// far the pointer is from it.
#[derive(Default)]
pub struct Splits {
    held: Option<(usize, f32)>,
}

impl Splits {
    /// The strip over line `which`, standing at `at` from the window's left and starting `top` under its top.
    /// `lean` moves the strip off the line (a web view on one side takes the pointer for itself).
    pub fn handle<V: 'static>(which: usize, at: f32, top: f32, lean: f32, splits: fn(&mut V) -> &mut Splits, cx: &mut Context<V>) -> AnyElement {
        div()
            .id(("split-handle", which))
            .absolute()
            .top(px(top))
            .bottom_0()
            .left(px(at - 4. + lean))
            .w(px(8.))
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, down: &MouseDownEvent, window, cx| {
                    splits(this).held = Some((which, f32::from(down.position.x) - at));
                    window.prevent_default();
                    cx.stop_propagation();
                }),
            )
            .into_any_element()
    }

    /// The held line and where the pointer asks it to stand now; the hold ends when the button is up.
    pub fn moved(&mut self, moved: &MouseMoveEvent) -> Option<(usize, f32)> {
        let (which, grip) = self.held?;
        if moved.pressed_button != Some(MouseButton::Left) {
            self.held = None;
            return None;
        }
        Some((which, f32::from(moved.position.x) - grip))
    }

    /// Lets the line go; true when one was held.
    pub fn release(&mut self) -> bool {
        self.held.take().is_some()
    }
}
