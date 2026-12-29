//! The controls of a macOS application, one of each, in the look of macOS 26: the push button, the default one, the
//! small one, the link and the icon button, the text field, the check box, the switch, the pop-up button, the
//! segmented control, the section of a grouped form, the list of a sheet with its rows and scroll bar, the sheet's
//! card and the alert's. Every other module that offers a control (`sheet`, `form`, `kit`) hands these on under the
//! names its application calls: a change of a control is made here, once.
//!
//! The measurements are the ones read in pictures of the Swift Trail's sheets (macOS 26). Where the Settings pages
//! had been read a little differently (a button's corners 6 against 6.5 and its grey a step darker, a text field 26
//! high against 24, a 16-point bordered check box against a 14-point grey one, the label's grey), these are the ones
//! kept, by the user's decision of 2026-12-27 that there is one control of each kind.
//!
//! A control is given its colours (`Ink`), which know the appearance and whether the window is the key one: the
//! default button, the check box, the switch and the chosen part of a segmented control are in the accent colour
//! only in the key window, as the system's are. A function ending in `_shell` gives the control without what it
//! holds or without the name a test finds it by, for a caller that puts its own inside.

use crate::symbols::{self, Symbol, Weight};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::*;
use gpui_kit::component::theme::ActiveTheme as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// SwiftUI's text sizes on macOS.
pub const BODY: f32 = 13.;
pub const CALLOUT: f32 = 12.;
pub const SUBHEADLINE: f32 = 11.;
pub const CAPTION: f32 = 10.;

/// The colours of a sheet, light or dark.
#[derive(Clone, Copy)]
pub struct Ink {
    pub dark: bool,
    /// The card of a sheet.
    pub card: Hsla,
    /// The card of an alert.
    pub alert: Hsla,
    /// The ground of a window's page.
    pub window: Hsla,
    /// The box of a section of a grouped form.
    pub group: Hsla,
    pub label: Hsla,
    pub secondary: Hsla,
    pub tertiary: Hsla,
    pub quaternary: Hsla,
    /// The fill of a push button, a pop-up button and an empty check box.
    pub fill: Hsla,
    pub field: Hsla,
    pub field_edge: Hsla,
    /// The line between two rows of a list.
    pub rule: Hsla,
    pub accent: Hsla,
    /// The bar of a selected row in the key window.
    pub selection: Hsla,
    pub red: Hsla,
    pub orange: Hsla,
    pub green: Hsla,
    /// Whether the window is the key window: the default button and the selection are in the accent colour only then.
    pub active: bool,
    /// Whether the greys are clear ones, for controls that stand on another ground than a page's or a card's
    /// (`Ink::clear`).
    pub clear: bool,
}

pub fn ink(window: &Window, cx: &App) -> Ink {
    ink_when(window.is_window_active(), cx)
}

/// The same where the window is not at hand: `active` says whether it is the key window.
pub fn ink_when(active: bool, cx: &App) -> Ink {
    ink_of(cx.theme().is_dark(), active)
}

/// The same for a window whose appearance is its own and not the theme's (an application where one window may be dark
/// beside a light one).
pub fn ink_of(dark: bool, active: bool) -> Ink {
    let grey = |light: u32, dark_one: u32| -> Hsla { rgb(if dark { dark_one } else { light }).into() };
    Ink {
        dark,
        card: grey(0xFFFFFF, 0x2A2A2A),
        // Read from the Swift app's pictures as the bytes are (not through a colour conversion): the card of an alert in
        // the key window, and the darker one of a window that is not.
        alert: if active { grey(0xEBEBEB, 0x2E2E2E) } else { grey(0xD7D7D7, 0x2A2A2A) },
        window: grey(0xFFFFFF, 0x1E1E1E),
        group: grey(0xF7F7F7, 0x282828),
        label: grey(0x242424, 0xDFDFDF),
        secondary: grey(0x808080, 0x9A9A9A),
        tertiary: grey(0xB8B8B8, 0x5C5C5C),
        quaternary: grey(0xE0E0E0, 0x444444),
        fill: grey(0xECECEC, 0x444444),
        field: grey(0xFFFFFF, 0x2C2C2C),
        field_edge: grey(0xEBEBEB, 0x444444),
        rule: grey(0xE6E6E6, 0x3C3C3C),
        accent: symbols::accent(rgb(0x007AFF).into()),
        selection: grey(0x0064E1, 0x0059D1),
        red: grey(0xFF3B30, 0xFF453A),
        orange: grey(0xFF9500, 0xFF9F0A),
        green: grey(0x34C759, 0x30D158),
        active,
        clear: false,
    }
}

impl Ink {
    /// The same greys as clear ones: over a page they give what the page's own are, and over another ground (a grey
    /// window, a material, a tinted box) they stand out from it as they do from a page. The system's own fills are
    /// clear (measured on macOS 26 over a grey of 128: black or white at 8%); the strengths here are those of the
    /// colours above over the page.
    pub fn clear(self) -> Ink {
        let over = |light: f32, dark: f32| if self.dark { white().opacity(dark) } else { black().opacity(light) };
        Ink {
            clear: true,
            label: over(0.858, 0.858),
            secondary: over(0.498, 0.551),
            tertiary: over(0.278, 0.275),
            quaternary: over(0.122, 0.169),
            fill: over(0.075, 0.169),
            field_edge: over(0.078, 0.169),
            group: over(0.031, 0.044),
            rule: over(0.098, 0.133),
            ..self
        }
    }
}

/// One block of text of a size, with macOS's line height for it.
pub fn text(size: f32) -> Div {
    div().text_size(px(size)).line_height(px(line(size)))
}

pub fn line(size: f32) -> f32 {
    match size as i32 {
        10 => 13.,
        11 => 14.,
        12 => 15.,
        13 => 16.,
        15 => 19.,
        _ => (size * 1.23).round(),
    }
}

/// An SF Symbol at its natural size for a point size.
pub fn sf(name: &'static str, point: f32, color: Hsla) -> AnyElement {
    symbols::sf(symbols::named(name), point, Weight::Regular, color)
}

/// A path cut in its middle when it is longer than `most` characters (`.truncationMode(.middle)`).
pub fn middle(text: &str, most: usize) -> String {
    let all: Vec<char> = text.chars().collect();
    if all.len() <= most || most < 3 {
        return text.to_string();
    }
    let keep = most - 1;
    let (head, tail) = (keep.div_ceil(2), keep / 2);
    format!("{}…{}", all[..head].iter().collect::<String>(), all[all.len() - tail..].iter().collect::<String>())
}

/// A word about a control when the pointer rests on it (SwiftUI's `.help`).
pub fn help<E: StatefulInteractiveElement>(element: E, words: impl Into<SharedString>) -> E {
    let words: SharedString = words.into();
    element.tooltip(move |window, cx| crate::hint::build(words.clone(), window, cx))
}

/// A sheet or an alert is drawn over everything else of its window, the layers a tab defers too (the line of the
/// Emails tab, the handle that folds a list, a popover): a deferred layer above theirs. A sheet has 8, an alert 9,
/// so an alert that comes while a sheet is open is over it.
pub fn over(layer: impl IntoElement, priority: usize) -> AnyElement {
    deferred(layer).with_priority(priority).into_any_element()
}

/// The dimmed window behind a sheet or an alert: it takes every click.
pub fn shade(id: impl Into<ElementId>, ink: &Ink) -> Stateful<Div> {
    shade_shell(ink).id(id)
}

/// The same without a name.
pub fn shade_shell(ink: &Ink) -> Div {
    div().absolute().inset_0().flex().items_center().justify_center().bg(black().opacity(if ink.dark { 0.45 } else { 0.2 })).occlude()
}

/// The card of a sheet: `width` wide (SwiftUI's `.frame(width:)`), 20 points of padding, 14 between its parts.
pub fn card(width: f32, ink: &Ink) -> Div {
    card_shell(width, ink).max_h(relative(0.96)).p(px(20.)).gap(px(14.)).line_height(px(16.))
}

/// The card alone: its fill, corners and shadow; what it holds and the room round it are the caller's.
pub fn card_shell(width: f32, ink: &Ink) -> Div {
    v_flex()
        .w(px(width))
        .rounded(px(16.))
        .bg(ink.card)
        .shadow(vec![BoxShadow { color: hsla(0., 0., 0., 0.12), offset: point(px(0.), px(8.)), blur_radius: px(28.), spread_radius: px(0.), inset: false }, BoxShadow { color: hsla(0., 0., 0., if ink.dark { 0.5 } else { 0.06 }), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(0.5), inset: false }])
        .text_size(px(BODY))
        .text_color(ink.label)
}

/// A sheet's title (`.font(.headline)`).
pub fn title(words: impl Into<SharedString>) -> crate::Seen {
    let words: SharedString = words.into();
    text(BODY).id("form-title").test_support().aria_label(words.clone()).font_weight(FontWeight::BOLD).child(words)
}

/// A sentence under a field (`.font(.callout).foregroundStyle(.secondary)`).
pub fn callout(words: impl Into<SharedString>, ink: &Ink) -> Div {
    text(CALLOUT).text_color(ink.secondary).whitespace_normal().child(words.into())
}

pub fn caption(words: impl Into<SharedString>, color: Hsla) -> Div {
    text(CAPTION).text_color(color).child(words.into())
}

/// What a button is.
#[derive(Clone, Copy, PartialEq)]
pub enum Push {
    Plain,
    /// The button Return presses: the accent colour in the key window.
    Default,
}

/// A push button as macOS 26 draws one: 24 points high, 12 of padding, its corners rounded by 6.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Push, on: bool, ink: &Ink) -> crate::Seen {
    let label: SharedString = label.into();
    button_shell(id, kind, on, ink).test_support().aria_label(label.clone()).child(text(BODY).whitespace_nowrap().child(label))
}

/// The button without its words: what it holds is the caller's (words, a symbol and words, a menu's arrow).
pub fn button_shell(id: impl Into<ElementId>, kind: Push, on: bool, ink: &Ink) -> Stateful<Div> {
    let prominent = kind == Push::Default && on && ink.active;
    let fill = if prominent {
        ink.accent
    } else if on {
        ink.fill
    } else if ink.dark {
        hsla(0., 0., 1., 0.06)
    } else if ink.clear {
        hsla(0., 0., 0., 0.04)
    } else {
        rgb(0xF5F5F5).into()
    };
    h_flex().id(id).flex_none().h(px(24.)).px(px(12.)).rounded(px(6.5)).justify_center().bg(fill).text_size(px(BODY)).text_color(if prominent { white() } else if on { ink.label } else { ink.tertiary }).when(on, |button| button.cursor_default().active(|button| button.opacity(0.8)))
}

/// A push button filled with a colour of the caller's (`.borderedProminent` with a tint), white words.
pub fn tinted_shell(id: impl Into<ElementId>, tint: Hsla, on: bool, ink: &Ink) -> Stateful<Div> {
    let made = button_shell(id, Push::Plain, on, ink);
    if on { made.bg(tint).text_color(white()) } else { made }
}

/// A destructive button of a window: a push button with red words.
pub fn danger_button(id: impl Into<ElementId>, label: impl Into<SharedString>, ink: &Ink) -> crate::Seen {
    button(id, label, Push::Plain, true, ink).text_color(ink.red)
}

/// SwiftUI's `.buttonStyle(.link)`: words in the accent colour.
pub fn link(id: impl Into<ElementId>, label: impl Into<SharedString>, size: f32, ink: &Ink) -> crate::Seen {
    let label: SharedString = label.into();
    div().id(id).test_support().aria_label(label.clone()).cursor_pointer().text_color(ink.accent).child(text(size).whitespace_nowrap().child(label))
}

/// A button that is an icon alone (`.buttonStyle(.borderless)`), with the application's hint.
pub fn icon_button(id: impl Into<ElementId>, name: &'static str, said: impl Into<SharedString>, on: bool, ink: &Ink) -> crate::Seen {
    let said: SharedString = said.into();
    let hint = said.clone();
    div().id(id).test_support().aria_label(said).flex_none().child(symbols::symbol(symbols::named(name), 16., if on { ink.secondary } else { ink.tertiary })).tooltip(move |window, cx| crate::hint::build(hint.clone(), window, cx))
}

/// A small push button (`.controlSize(.small)`): 20 points high, 11-point words.
pub fn small_button(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, ink: &Ink) -> crate::Seen {
    let label: SharedString = label.into();
    h_flex().id(id).test_support().aria_label(label.clone()).flex_none().h(px(20.)).px(px(9.)).rounded(px(5.)).justify_center().bg(if on { ink.fill } else { ink.fill.opacity(0.5) }).text_color(if on { ink.label } else { ink.tertiary }).when(on, |button| button.active(|button| button.opacity(0.8))).child(text(SUBHEADLINE).whitespace_nowrap().child(label))
}

/// The line at the foot of a sheet: a spinner while the action is at work, Cancel (when the sheet has one) and the
/// action, at the right, 8 points apart.
pub fn actions(acting: bool, buttons: Vec<AnyElement>) -> Div {
    h_flex().w_full().gap(px(8.)).items_center().when(acting, |line| line.child(spinner())).child(div().flex_1()).children(buttons)
}

/// A rounded-border text field: 24 points high, the border a point outside it; the accent ring while it has the keys.
pub fn field(state: &Entity<InputState>, id: impl Into<ElementId>, window: &Window, cx: &App, ink: &Ink) -> Div {
    // The ring of the keys is drawn only in the key window, as the system does.
    let focused = ink.active && state.read(cx).focus_handle(cx).is_focused(window);
    field_frame(focused, ink).flex_1().min_w_0().child(Input::new(state).id(id).appearance(false).text_size(px(BODY)).pl(px(6.)).pr(px(6.)))
}

/// The same in a window's page, where its border counts in its size: 26 points high with the border, which stands
/// inside the room the field is given.
pub fn tall_field(state: &Entity<InputState>, id: impl Into<ElementId>, window: &Window, cx: &App, ink: &Ink) -> Div {
    field(state, id, window, cx, ink).m(px(1.))
}

/// The frame of a text field without its input; `focused`: with the ring of the keys.
pub fn field_frame(focused: bool, ink: &Ink) -> Div {
    let edge = if focused { BoxShadow { color: ink.accent.opacity(0.5), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(3.), inset: false } } else { BoxShadow { color: ink.field_edge, offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(1.), inset: false } };
    h_flex().h(px(24.)).rounded(px(6.)).bg(ink.field).shadow(vec![edge]).text_size(px(BODY))
}

/// A text field without a border (`.textFieldStyle(.plain)`, or a field of a labelled row).
pub fn plain_field(state: &Entity<InputState>, id: impl Into<ElementId>) -> Div {
    div().flex_1().min_w_0().text_size(px(BODY)).child(Input::new(state).id(id).appearance(false).text_size(px(BODY)).pl(px(0.)).pr(px(0.)))
}

/// A text editor of several lines with a hairline round it (`TextEditor` with a quaternary stroke).
pub fn editor(state: &Entity<TextareaState>, height: f32, ink: &Ink) -> Div {
    use gpui_kit::component::Sizable as _;
    div().w_full().min_h(px(height)).rounded(px(6.)).border_1().border_color(ink.quaternary).bg(ink.field).text_size(px(BODY)).child(Textarea::new(state).with_size(gpui_kit::component::Size::XSmall).appearance(false).text_size(px(BODY)).px(px(1.)))
}

/// A check box alone: 16 points, grey when empty, the accent colour with a white tick when on.
pub fn tick(on: bool, able: bool, ink: &Ink) -> Div {
    div()
        .flex_none()
        .size(px(16.))
        .p(px(1.))
        .child(div().size(px(14.)).rounded(px(4.)).flex().items_center().justify_center().when(on, |b| b.bg(if ink.active { ink.accent } else { ink.tertiary }).child(symbols::sf(Symbol::new("checkmark", IconName::Check), 9., Weight::Bold, white()))).when(!on, |b| b.bg(if ink.dark { hsla(0., 0., 1., 0.14) } else if ink.clear { hsla(0., 0., 0., 0.11) } else { rgb(0xE3E3E3).into() })))
        .when(!able, |b| b.opacity(0.5))
}

/// A check box with its words (`Toggle` on macOS).
pub fn checkbox(id: impl Into<ElementId>, on: bool, label: impl Into<SharedString>, able: bool, ink: &Ink) -> crate::Seen {
    let label: SharedString = label.into();
    h_flex().id(id).test_support().aria_label(format!("{label}{}", if on { " · on" } else { "" })).flex_none().gap(px(6.)).child(tick(on, able, ink)).child(text(BODY).text_color(if able { ink.label } else { ink.tertiary }).child(label))
}

/// A pop-up button (`Picker` in a form): a symbol, the chosen value and the two small arrows.
pub fn popup(id: impl Into<ElementId>, symbol: Option<Symbol>, value: impl Into<SharedString>, ink: &Ink) -> crate::Seen {
    let value: SharedString = value.into();
    popup_shell(id, ink).test_support().aria_label(value.clone()).children(symbol.map(|symbol| symbols::framed(symbol, 12., Weight::Regular, ink.label, 18.))).child(text(BODY).whitespace_nowrap().child(value)).child(popup_arrows("chevron.up.chevron.down", ink))
}

/// The pop-up button without what it holds.
pub fn popup_shell(id: impl Into<ElementId>, ink: &Ink) -> Stateful<Div> {
    h_flex().id(id).flex_none().h(px(24.)).pl(px(11.)).pr(px(9.)).gap(px(7.)).rounded(px(6.5)).bg(ink.fill).text_size(px(BODY)).text_color(ink.label)
}

/// The arrows at the right of a pop-up button (`chevron.up.chevron.down`) or of a button that pulls a menu down
/// (`chevron.down`).
pub fn popup_arrows(name: &'static str, ink: &Ink) -> Div {
    div().pl(px(9.)).flex_none().child(symbols::sf(Symbol::new(name, IconName::ChevronsUpDown), 9., Weight::Semibold, ink.label))
}

/// A segmented control (`Picker` with `.pickerStyle(.segmented)`): parts of one width, the chosen one filled, in the
/// accent colour while the window is the key one.
pub fn segmented(id: &'static str, parts: &[&'static str], chosen: usize, ink: &Ink) -> (Div, Vec<crate::Seen>) {
    let made = parts.iter().enumerate().map(|(index, part)| segment_shell(SharedString::from(format!("{id}-{index}")), *part, index == chosen, ink).test_support().aria_label(format!("{part}{}", if index == chosen { " · chosen" } else { "" }))).collect();
    (segment_track(ink).grid().grid_cols(parts.len() as u16), made)
}

/// One part of a segmented control.
pub fn segment_shell(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, ink: &Ink) -> Stateful<Div> {
    h_flex()
        .id(id)
        .h(px(24.))
        .px(px(12.))
        .rounded(px(6.5))
        .justify_center()
        .when(on, |part| part.bg(if ink.active { rgb(0x0077F9).into() } else if ink.dark { hsla(0., 0., 1., 0.25) } else { Hsla::from(rgb(0xCFCFCF)) }))
        .child(text(BODY).whitespace_nowrap().when(on && ink.active, |text| text.text_color(white())).child(label.into()))
}

/// The track its parts stand on.
pub fn segment_track(ink: &Ink) -> Div {
    div().flex_none().h(px(24.)).rounded(px(6.5)).bg(ink.fill)
}

/// A switch, as macOS 26 draws a small one: 44 × 20, its knob a capsule.
pub fn switch(id: impl Into<ElementId>, on: bool, said: impl Into<SharedString>, ink: &Ink) -> crate::Seen {
    switch_shell(id, on, ink).test_support().aria_label(said)
}

/// The switch without what a test reads of it.
pub fn switch_shell(id: impl Into<ElementId>, on: bool, ink: &Ink) -> Stateful<Div> {
    div().id(id).flex_none().w(px(44.)).h(px(20.)).rounded_full().bg(if on { if ink.active { ink.accent } else { ink.tertiary } } else { ink.fill }).p(px(2.)).child(div().w(px(27.)).h(px(16.)).rounded_full().bg(white()).when(on, |knob| knob.ml(px(13.))).shadow(vec![BoxShadow { color: black().opacity(0.15), offset: point(px(0.), px(0.5)), blur_radius: px(1.5), spread_radius: px(0.), inset: false }]))
}

/// A page's button in the bar of a Settings window, as macOS 26 draws a `TabView`'s there: a symbol over the page's
/// name, 48 points high and `width` wide; the chosen one in the accent colour on a pale rounded box. `quiet`: the
/// window is not the key one and the appearance is light, where the system greys the bar.
pub fn page_tab(id: impl Into<ElementId>, name: impl Into<SharedString>, symbol: &'static str, width: f32, selected: bool, quiet: bool, ink: &Ink) -> crate::Seen {
    let name: SharedString = name.into();
    let (idle_icon, idle_label): (Hsla, Hsla) = if ink.dark { (rgb(0x9A9A9A).into(), rgb(0xA6A6A6).into()) } else { (rgb(0x7F7F7F).into(), rgb(0x737373).into()) };
    v_flex()
        .id(id)
        .test_support()
        .aria_label(name.clone())
        .w(px(width))
        .h(px(48.))
        .flex_none()
        .items_center()
        .rounded(px(8.))
        .when(selected, |tab| tab.bg(if ink.dark { rgb(0x2E2E2E) } else if quiet { rgb(0xF0F0F0) } else { rgb(0xFAFAFA) }).border(px(0.5)).border_color(if ink.dark { rgb(0x444444) } else if quiet { rgb(0xD9D9D9) } else { rgb(0xD4D4D4) }).shadow(vec![BoxShadow { color: black().opacity(0.06), offset: point(px(0.), px(2.)), blur_radius: px(4.), spread_radius: px(0.), inset: false }]))
        .child(div().pt(px(1.5)).child(symbols::symbol(symbols::named(symbol), 26., if selected && quiet { rgb(0x787878).into() } else if selected { ink.accent } else { idle_icon })))
        .child(text(11.).pt(px(1.5)).whitespace_nowrap().text_color(if selected && quiet { rgb(0x6C6C6C).into() } else if selected { ink.accent } else if quiet { rgb(0xBEBEBE).into() } else { idle_label }).child(name))
}

/// The header of a section of a grouped form: bold words. The room round it is the caller's.
pub fn header(title: impl Into<SharedString>, ink: &Ink) -> Div {
    text(BODY).font_weight(FontWeight::BOLD).text_color(ink.label).child(title.into())
}

/// The box of a section of a grouped form: its rows with a line between them.
pub fn group(rows: Vec<AnyElement>, ink: &Ink) -> Div {
    let mut made = v_flex().rounded(px(10.)).bg(ink.group).px(px(10.));
    let last = rows.len().saturating_sub(1);
    for (index, row) in rows.into_iter().enumerate() {
        made = made.child(div().w_full().when(index < last, |row| row.border_b_1().border_color(ink.rule)).child(row));
    }
    made
}

/// A label: a symbol and words (`Label(_, systemImage:)`).
pub fn label(name: &'static str, words: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    h_flex().items_start().gap(px(6.)).text_color(color).child(div().pt(px(1.)).child(symbols::symbol(symbols::named(name), size + 2., color))).child(text(size).flex_1().min_w_0().child(words.into()))
}

/// The box of a list in a sheet (`List` clipped to rounded corners of 8): `height` high, its rows scroll.
pub fn list(id: impl Into<ElementId>, height: f32, ink: &Ink) -> Stateful<Div> {
    v_flex().id(id).w_full().h(px(height)).rounded(px(8.)).bg(ink.field).overflow_y_scroll()
}

/// A row of such a list: the selected one is a rounded bar, in the accent colour while the window is the key one.
pub fn row(id: impl Into<ElementId>, selected: bool, ink: &Ink) -> Stateful<Div> {
    h_flex().id(id).mx(px(10.)).px(px(6.)).rounded(px(6.)).when(selected, |row| row.bg(if ink.active { ink.selection } else { ink.quaternary }).text_color(if ink.active { white() } else { ink.label }))
}

/// The header of a section of such a list: small, semibold, grey, with a line under it.
pub fn section_header(id: impl Into<ElementId>, first: bool, words: Div, ink: &Ink) -> Stateful<Div> {
    v_flex().id(id).flex_none().ml(px(16.)).pt(px(if first { 0. } else { 12. })).pb(px(9.5)).child(words.pr(px(16.)).text_size(px(SUBHEADLINE)).line_height(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(ink.secondary)).child(div().mt(px(7.)).h(px(1.)).bg(ink.rule))
}

/// The colour of a row's second line: white over the accent bar, secondary otherwise.
pub fn second(selected: bool, ink: &Ink) -> Hsla {
    if selected && ink.active { white().opacity(0.8) } else { ink.secondary }
}

/// The line between two rows of a list, from where the words start.
pub fn rule(inset: f32, ink: &Ink) -> Div {
    div().ml(px(inset)).mr(px(32.)).h(px(0.5)).flex_none().bg(ink.rule)
}

/// `ContentUnavailableView` in a sheet: a large symbol, a bold title and a description.
pub fn unavailable(name: &'static str, title_words: impl Into<SharedString>, description: Option<String>, ink: &Ink) -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .px(px(28.))
        .child(h_flex().h(px(56.)).justify_center().child(sf(name, 38., ink.tertiary)))
        .child(div().mt(px(18.)).text_size(px(15.)).line_height(px(19.)).font_weight(FontWeight::BOLD).text_color(ink.secondary).text_center().child(title_words.into()))
        .children(description.map(|words| div().mt(px(6.)).text_size(px(15.)).line_height(px(20.)).text_color(ink.secondary).text_center().child(words)))
}

/// `ProgressView("…")` in the middle of its place.
pub fn reading(words: impl Into<SharedString>, ink: &Ink) -> Div {
    v_flex().size_full().items_center().justify_center().gap(px(8.)).child(gpui_kit::component::spinner::Spinner::new()).child(text(BODY).text_color(ink.secondary).child(words.into()))
}

/// The small spinner beside a sheet's buttons while its work goes on (`ProgressView().controlSize(.small)`).
pub fn spinner() -> impl IntoElement {
    use gpui_kit::component::Sizable as _;
    gpui_kit::component::spinner::Spinner::new().with_size(gpui_kit::component::Size::XSmall)
}

/// A whole sheet over the window: the shade, the card with its title, its content and the line of buttons.
/// `keys`: where the keys rest in a sheet that has no field, so that Return and Escape reach the window.
/// The shade is given back so that the caller can hear actions on it.
#[allow(clippy::too_many_arguments)]
pub fn sheet(width: f32, title_words: Option<String>, content: Vec<AnyElement>, acting: bool, buttons: Vec<AnyElement>, keys: Option<&FocusHandle>, ink: &Ink) -> Stateful<Div> {
    sheet_spaced(width, 14., title_words, content, acting, buttons, keys, ink)
}

/// The same with another distance between its parts (a sheet that is not a `SheetFrame`: `VStack(spacing: 12)`).
#[allow(clippy::too_many_arguments)]
pub fn sheet_spaced(width: f32, spacing: f32, title_words: Option<String>, content: Vec<AnyElement>, acting: bool, buttons: Vec<AnyElement>, keys: Option<&FocusHandle>, ink: &Ink) -> Stateful<Div> {
    shade("form", ink).when_some(keys, |shade, keys| shade.track_focus(keys)).child(card(width, ink).gap(px(spacing)).id("sheet").children(title_words.map(title)).children(content).child(actions(acting, buttons)))
}

/// A list with its rows and the system's scroll bar when they do not fit: `height` high, 10 points above the rows.
pub fn scrolled(id: impl Into<ElementId>, height: f32, handle: &ScrollHandle, rows: Vec<AnyElement>, ink: &Ink) -> Div {
    // A list with nothing in it has nothing to scroll: no thumb, whatever the handle remembers of an earlier list.
    let bar = if rows.is_empty() { None } else { scrollbar(handle, ink) };
    div().relative().w_full().h(px(height)).rounded(px(8.)).bg(ink.field).overflow_hidden().child(v_flex().id(id).size_full().overflow_y_scroll().track_scroll(handle).py(px(10.)).children(rows)).children(bar)
}

/// The scroll bar the system draws when it always shows them: a grey thumb 11 points wide at the right.
pub fn scrollbar(handle: &ScrollHandle, ink: &Ink) -> Option<Div> {
    scrollbar_of(handle, 0., ink.dark)
}

/// The same for what scrolls under a bar of `bar` points that the system counts as part of what is seen (its thumb
/// is longer), in the dark or the light appearance. None when everything fits.
pub fn scrollbar_of(handle: &ScrollHandle, bar: f32, dark: bool) -> Option<Div> {
    let (bounds, most, offset) = (handle.bounds(), handle.max_offset(), handle.offset());
    let (view, most, at) = (f32::from(bounds.size.height), f32::from(most.y), -f32::from(offset.y));
    if most <= 0.5 || view <= 20. {
        return None;
    }
    let track = view - 6.;
    let thumb = (track * (view + bar) / (view + bar + most)).max(24.);
    let top = 3. + (track - thumb) * (at / most).clamp(0., 1.);
    Some(div().absolute().top_0().right_0().w(px(14.)).h_full().child(div().absolute().top(px(top)).right(px(3.)).w(px(11.)).h(px(thumb)).rounded_full().bg(if dark { rgb(0x8A8A8A) } else { rgb(0x7A7A7A) })))
}

/// What an alert's button is.
#[derive(Clone, Copy, PartialEq)]
pub enum Answer {
    /// The one Return presses: the accent colour.
    Default,
    /// The one Return presses when it removes or erases (`role: .destructive`): the accent colour in the key window
    /// as any default button, pale red with red words in a window that is not.
    Destructive,
    Plain,
}

/// A button of an alert: as wide as the card, 30 points high, a pill.
pub fn answer(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Answer, ink: &Ink) -> crate::Seen {
    let label: SharedString = label.into();
    answer_shell(id, label.clone(), kind, ink).test_support().aria_label(label)
}

/// The same without what a test reads of it.
pub fn answer_shell(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Answer, ink: &Ink) -> Stateful<Div> {
    let prominent = kind != Answer::Plain && ink.active;
    let red = kind == Answer::Destructive && !ink.active;
    h_flex()
        .id(id)
        .w_full()
        .h(px(30.))
        .rounded_full()
        .justify_center()
        .bg(if prominent { ink.accent } else if red { pale_red(ink) } else { plain_answer(ink) })
        .text_color(if prominent { white() } else if red { ink.red } else { ink.label })
        .active(|button| button.opacity(0.8))
        .child(text(BODY).font_weight(if prominent { crate::looks::MEDIUM } else { FontWeight::NORMAL }).child(label.into()))
}

/// The fill of an alert's button that is not the default one.
pub fn plain_answer(ink: &Ink) -> Hsla {
    if ink.dark {
        hsla(0., 0., 1., 0.12)
    } else if ink.active {
        rgb(0xDBDBDB).into()
    } else {
        rgb(0xC8C8C8).into()
    }
}

/// The pale red of an alert's button that removes or erases.
pub fn pale_red(ink: &Ink) -> Hsla {
    if ink.dark { ink.red.opacity(0.3) } else { rgb(0xE4B2B3).into() }
}

/// A button of an alert that cannot be pressed now: paler, its words grey.
pub fn unable<E: Styled>(button: E, ink: &Ink) -> E {
    if ink.dark { button.opacity(0.45) } else { button.bg(rgb(0xE3E3E3)).text_color(rgb(0xA8A8A8)) }
}

/// The card of a confirmation (`confirmationDialog`): 260 points wide, the bold title and the message at the left,
/// then what it holds besides (a text field), then the buttons one under the other, each as wide as the card.
pub fn alert_card(id: impl Into<ElementId>, title_words: impl Into<SharedString>, message: Option<String>, extra: Vec<AnyElement>, buttons: Vec<AnyElement>, ink: &Ink) -> crate::Seen {
    card_of_alert(id, title_words, message, extra, v_flex().w_full().pt(px(15.)).gap(px(4.)).children(buttons), ink)
}

/// The card of an alert (`alert`) with two buttons: they stand side by side, Cancel at the left and the default
/// one at the right, each half the card (112 points, 6 apart).
pub fn alert_card_side(id: impl Into<ElementId>, title_words: impl Into<SharedString>, message: Option<String>, extra: Vec<AnyElement>, buttons: Vec<AnyElement>, ink: &Ink) -> crate::Seen {
    card_of_alert(id, title_words, message, extra, h_flex().w_full().pt(px(15.)).gap(px(6.)).children(buttons.into_iter().map(|button| div().flex_1().min_w_0().child(button))), ink)
}

fn card_of_alert(id: impl Into<ElementId>, title_words: impl Into<SharedString>, message: Option<String>, extra: Vec<AnyElement>, buttons: Div, ink: &Ink) -> crate::Seen {
    let title_words: SharedString = title_words.into();
    let said = match &message {
        Some(message) => format!("{title_words} {message}"),
        None => title_words.to_string(),
    };
    alert_shell(title_words, message, extra, buttons, ink).id(id).test_support().aria_label(said)
}

/// The card of an alert without a name: 260 wide, the bold title, the message, what it holds besides, its buttons.
pub fn alert_shell(title_words: impl Into<SharedString>, message: Option<String>, extra: Vec<AnyElement>, buttons: Div, ink: &Ink) -> Div {
    v_flex()
        .occlude()
        .w(px(260.))
        .px(px(15.))
        .pt(px(20.))
        .pb(px(15.))
        .rounded(px(25.))
        .bg(ink.alert)
        .shadow(vec![BoxShadow { color: hsla(0., 0., 0., 0.22), offset: point(px(0.), px(10.)), blur_radius: px(32.), spread_radius: px(0.), inset: false }, BoxShadow { color: hsla(0., 0., 0., if ink.dark { 0.6 } else { 0.3 }), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(0.5), inset: false }])
        .text_color(ink.label)
        .child(text(BODY).px(px(6.)).font_weight(FontWeight::BOLD).whitespace_normal().child(title_words.into()))
        .children(message.map(|message| v_flex().px(px(6.)).pt(px(9.)).gap(px(16.)).children(message.split("\n\n").map(|part| text(BODY).whitespace_normal().child(part.to_string())).collect::<Vec<_>>())))
        .children(extra.into_iter().map(|one| div().px(px(13.)).pt(px(15.)).child(one)))
        .child(buttons)
}

/// A confirmation over the window, which is dimmed and takes no click while it stands. This is the one alert of the
/// application: the assistant's approvals and the windows' confirmations use it too.
pub fn alert(id: &'static str, title_words: impl Into<SharedString>, message: Option<String>, extra: Vec<AnyElement>, buttons: Vec<AnyElement>, ink: &Ink) -> AnyElement {
    let title_words: SharedString = title_words.into();
    over(shade(SharedString::from(format!("{id}-shade")), ink).child(named(id, &title_words)).child(alert_card(id, title_words, message, extra, buttons, ink)), 9)
}

/// The title of an alert alone under `<id>-title`, for what reads the window (it takes no room).
pub fn named(id: &'static str, title: &SharedString) -> impl IntoElement {
    div().id(SharedString::from(format!("{id}-title"))).test_support().aria_label(title.clone()).absolute().top_0().left_0().size(px(1.))
}

/// The same for an `alert` with two buttons (Cancel first, the default one second): side by side.
pub fn alert_side(id: &'static str, title_words: impl Into<SharedString>, message: Option<String>, extra: Vec<AnyElement>, buttons: Vec<AnyElement>, ink: &Ink) -> AnyElement {
    let title_words: SharedString = title_words.into();
    over(shade(SharedString::from(format!("{id}-shade")), ink).child(named(id, &title_words)).child(alert_card_side(id, title_words, message, extra, buttons, ink)), 9)
}

// MARK: the controls the applications drew themselves until 2026-12-27

/// A push button with a symbol before its words, and the arrow of a menu after them when it pulls one down. 24 points
/// high; `small`: 20 high with 11 point words (`.controlSize(.small)`).
pub fn button_with(id: impl Into<ElementId>, symbol: Option<&'static str>, label: impl Into<SharedString>, menu: bool, small: bool, kind: Push, on: bool, ink: &Ink) -> crate::Seen {
    let label: SharedString = label.into();
    let size = if small { SUBHEADLINE } else { BODY };
    let color = if kind == Push::Default && on && ink.active { white() } else if on { ink.label } else { ink.tertiary };
    let made = button_shell(id, kind, on, ink).gap(px(if small { 3. } else { 5. }));
    let made = if small { made.h(px(20.)).px(px(9.)).rounded(px(5.)).text_size(px(SUBHEADLINE)) } else { made };
    made.test_support()
        .aria_label(label.clone())
        .children(symbol.map(|name| sf(name, size, color)))
        .child(text(size).whitespace_nowrap().child(label))
        .children(menu.then(|| sf("chevron.down", if small { 7. } else { 8. }, if on { ink.secondary } else { ink.tertiary })))
}

/// A push button that is a symbol alone in the button's frame: `width` wide, 24 high (`small`: 20). `said` is what a
/// test reads of it; its hint is the caller's.
pub fn symbol_button(id: impl Into<ElementId>, symbol: &'static str, said: impl Into<SharedString>, width: f32, small: bool, on: bool, ink: &Ink) -> crate::Seen {
    let made = button_shell(id, Push::Plain, on, ink).w(px(width)).px_0();
    let made = if small { made.h(px(20.)).rounded(px(5.)) } else { made };
    made.test_support().aria_label(said).child(sf(symbol, if small { SUBHEADLINE } else { BODY }, if on { ink.label } else { ink.tertiary }))
}

/// A button without a frame that pulls a menu down: its words and one small arrow (`Menu` with `.menuStyle(.borderlessButton)`).
pub fn plain_pulldown(id: impl Into<ElementId>, label: impl Into<SharedString>, size: f32, color: Hsla) -> Stateful<Div> {
    h_flex().id(id).flex_none().gap(px(3.)).text_color(color).child(text(size).truncate().child(label.into())).child(sf("chevron.down", (size - 5.).max(7.), color))
}

/// A capsule with a few words (a state, a kind, a count), a symbol before them when one is given: `size` point words
/// on `fill`. What it holds besides (a button that removes it) is the caller's.
pub fn capsule(symbol: Option<&'static str>, words: impl Into<SharedString>, size: f32, fill: Hsla, color: Hsla) -> Div {
    h_flex().flex_none().gap(px(3.)).px(px(if size > 11. { 8. } else { 6. })).py(px(if size > 11. { 2. } else { 1.5 })).rounded_full().bg(fill).text_color(color).children(symbol.map(|name| sf(name, size, color))).child(text(size).whitespace_nowrap().child(words.into()))
}

/// The capsule without its words: what it holds, in what order, is the caller's (a dot or a button before the words,
/// a button that removes it after them).
pub fn capsule_shell(size: f32, fill: Hsla, color: Hsla) -> Div {
    h_flex().flex_none().gap(px(3.)).px(px(if size > 11. { 8. } else { 6. })).py(px(if size > 11. { 2. } else { 1.5 })).rounded_full().bg(fill).text_size(px(size)).text_color(color)
}

/// The box of a file shown as a chip (an attachment): rounded by 6, a quiet fill; its icon, name and size are the
/// caller's.
pub fn chip_shell(ink: &Ink) -> Div {
    h_flex().flex_none().gap(px(6.)).px(px(8.)).py(px(4.)).rounded(px(6.)).bg(ink.fill).text_color(ink.label)
}

/// A button without a frame that pulls a menu down and shows a symbol in place of words.
pub fn plain_pulldown_of(id: impl Into<ElementId>, symbol: &'static str, size: f32, color: Hsla) -> Stateful<Div> {
    h_flex().id(id).flex_none().gap(px(3.)).text_color(color).child(sf(symbol, size, color)).child(sf("chevron.down", (size - 5.).max(7.), color))
}

/// The pale fill of a capsule of a colour: the colour at 14%.
pub fn pale(color: Hsla) -> Hsla {
    color.opacity(0.14)
}

/// A search field: the magnifying glass, the input without a frame of its own, and the button that clears it while
/// there are words (`clear`, the caller's, with its click). `height`: 24 in a row of controls, 26 or 28 in a bar.
pub fn search_field(state: &Entity<InputState>, id: impl Into<ElementId>, height: f32, clear: Option<AnyElement>, window: &Window, cx: &App, ink: &Ink) -> Div {
    let focused = ink.active && state.read(cx).focus_handle(cx).is_focused(window);
    search_frame(height, focused, ink).child(Input::new(state).id(id).appearance(false).text_size(px(BODY)).pl(px(0.)).pr(px(0.))).children(clear)
}

/// The frame of a search field with its magnifying glass; what is typed in is the caller's.
pub fn search_frame(height: f32, focused: bool, ink: &Ink) -> Div {
    field_frame(focused, ink).h(px(height)).rounded(px(if height > 24. { 7. } else { 6. })).pl(px(6.)).pr(px(5.)).gap(px(4.)).child(sf("magnifyingglass", BODY, ink.secondary))
}

/// The button that clears a search field: the filled cross.
pub fn clear_button(id: impl Into<ElementId>, ink: &Ink) -> Stateful<Div> {
    div().id(id).flex_none().child(sf("xmark.circle.fill", BODY, ink.secondary))
}

/// The frame of a text of several lines (`TextEditor`): the field's fill and edge, the accent ring while it has the
/// keys. What is inside (an editor, plain text, its height) is the caller's.
pub fn area_frame(focused: bool, ink: &Ink) -> Div {
    let edge = if focused { BoxShadow { color: ink.accent.opacity(0.5), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(3.), inset: false } } else { BoxShadow { color: ink.field_edge, offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(1.), inset: false } };
    div().rounded(px(6.)).bg(ink.field).shadow(vec![edge]).text_size(px(BODY)).text_color(ink.label)
}

/// A check box that may be neither on nor off (`None`: some of what it stands for is on): a dash in the filled box.
pub fn tick_of(state: Option<bool>, able: bool, ink: &Ink) -> Div {
    match state {
        Some(on) => tick(on, able, ink),
        None => div().flex_none().size(px(16.)).p(px(1.)).when(!able, |made| made.opacity(0.5)).child(div().size(px(14.)).rounded(px(4.)).flex().items_center().justify_center().bg(if ink.active { ink.accent } else { ink.tertiary }).child(div().w(px(8.)).h(px(2.)).rounded_full().bg(white()))),
    }
}

/// A radio button: a circle of 16 points, filled with the accent colour and a white dot when it is the chosen one.
pub fn radio(id: impl Into<ElementId>, on: bool, said: impl Into<SharedString>, ink: &Ink) -> crate::Seen {
    div()
        .id(id)
        .test_support()
        .aria_label(said)
        .flex_none()
        .size(px(16.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .when(on, |made| made.bg(if ink.active { ink.accent } else { ink.tertiary }).child(div().size(px(6.)).rounded_full().bg(white())))
        .when(!on, |made| made.bg(ink.field).border_1().border_color(ink.tertiary))
}

/// A stepper: two small arrows one over the other in one frame, 15 × 22. The halves are the caller's to hear.
pub fn stepper(up: impl Into<ElementId>, down: impl Into<ElementId>, ink: &Ink) -> (Div, Stateful<Div>, Stateful<Div>) {
    let half = |id: ElementId, name: &'static str| div().id(id).w_full().h(px(11.)).flex().items_center().justify_center().child(sf(name, 7., ink.label)).active(|half| half.opacity(0.6));
    (v_flex().flex_none().w(px(15.)).h(px(22.)).rounded(px(5.)).bg(ink.fill).overflow_hidden(), half(up.into(), "chevron.up"), half(down.into(), "chevron.down"))
}

/// One part of a small segmented control (`.controlSize(.small)`): 20 high, 11 point words or a symbol.
pub fn small_segment(id: impl Into<ElementId>, symbol: Option<&'static str>, label: Option<SharedString>, on: bool, ink: &Ink) -> Stateful<Div> {
    let color = if on && ink.active { white() } else { ink.label };
    h_flex()
        .id(id)
        .h(px(20.))
        .px(px(9.))
        .gap(px(3.))
        .rounded(px(5.))
        .justify_center()
        .when(on, |part| part.bg(if ink.active { rgb(0x0077F9).into() } else if ink.dark { hsla(0., 0., 1., 0.25) } else { Hsla::from(rgb(0xCFCFCF)) }))
        .children(symbol.map(|name| sf(name, SUBHEADLINE, color)))
        .children(label.map(|label| text(SUBHEADLINE).whitespace_nowrap().text_color(color).child(label)))
}

/// The track of a small segmented control.
pub fn small_segment_track(ink: &Ink) -> Div {
    h_flex().flex_none().h(px(20.)).rounded(px(5.)).bg(ink.fill)
}

/// A button of a formatting bar that stays pressed while its style is on: `width` × 22, what it shows is the
/// caller's (a symbol, a styled letter).
pub fn bar_toggle(id: impl Into<ElementId>, on: bool, width: f32, ink: &Ink) -> Stateful<Div> {
    div().id(id).flex_none().w(px(width)).h(px(22.)).rounded(px(5.)).flex().items_center().justify_center().text_color(if on && ink.active { ink.accent } else { ink.label }).when(on, |made| made.bg(ink.fill)).active(|made| made.opacity(0.7))
}

/// The handle that folds a list away: a small framed arrow, 16 × 22.
pub fn fold_handle(id: impl Into<ElementId>, symbol: &'static str, ink: &Ink) -> Stateful<Div> {
    div().id(id).flex_none().w(px(16.)).h(px(22.)).rounded(px(5.)).flex().items_center().justify_center().bg(ink.fill).child(sf(symbol, 9., ink.secondary))
}

// MARK: controls of a given size and state, for a window that is laid out by measured places
//
// The sizes were read from the system's own controls of macOS 26 (a small AppKit program linked with that system's
// SDK, 2026-12-27): push button 24 high with 12 of padding, small 20 with 10; a symbol alone 38.5 wide; pop-up button
// 88 for a title of 40.5; progress bar 8 high; the spinner of 16 points: eight spokes of 2 × 5. Where the library had
// a control already, its look is kept.

/// A plain button (`kept::PlainButton`), a label with no face: the factor on the opacity of each of its layers while it is
/// held, and when it is disabled. Measured on SwiftUI's `.plain` (macOS 27.3.1).
pub const PLAIN_PRESSED: f32 = 0.75;
pub const PLAIN_DISABLED: f32 = 0.5;

/// The sizes of the controls, for a caller that lays out by them: the height of a push button, a pop-up button, a
/// segmented control and a text field, and of the small ones; a switch, a check box, a stepper; the spinner; the width
/// a scroll bar takes from what it scrolls.
pub const HEIGHT: f32 = 24.;
pub const SMALL_HEIGHT: f32 = 20.;
pub const SWITCH: (f32, f32) = (44., 20.);
pub const TICK: f32 = 16.;
/// Between a check box and its words.
pub const TICK_GAP: f32 = 6.;
pub const STEPPER: (f32, f32) = (15., 22.);
pub const SPINNER: f32 = 16.;
pub const SCROLL_BAR: f32 = 15.;

/// The width of one line of the system's font at `size` points, up to the next half point.
pub fn words_width(words: &str, size: f32, window: &Window) -> f32 {
    if words.is_empty() {
        return 0.;
    }
    let words: SharedString = words.replace(['\n', '\r'], " ").into();
    let run = TextRun { len: words.len(), font: font(".SystemUIFont"), color: black(), background_color: None, underline: None, strikethrough: None };
    let width = f32::from(window.text_system().shape_line(words, px(size), &[run], None).width);
    (width * 2. - 0.001).ceil() / 2.
}

/// What fills a push button.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Face {
    #[default]
    Plain,
    /// The button Return presses: the accent colour in the key window.
    Default,
    /// A colour of the caller's (`.borderedProminent` with a tint), white words; plain in a window that is not the key one.
    Tint(Hsla),
    /// A button that stays pressed and is on now (`.toggleStyle(.button)`): the accent colour in the key window.
    On,
}

/// The size of a push button (`push_button`) with this symbol and with words `words` points wide; one of the two may
/// be missing.
pub fn push_size(symbol: Option<&'static str>, words: Option<f32>, small: bool) -> Size<Pixels> {
    let icon = symbol.map(|name| symbols::size_of(symbols::named(name), if small { SUBHEADLINE } else { BODY }, Weight::Regular).0);
    let gap = if icon.is_some() && words.is_some() { if small { 3. } else { 5. } } else { 0. };
    let padding = if small { 10. } else { 12. };
    size(px(icon.unwrap_or(0.) + gap + words.unwrap_or(0.) + 2. * padding), px(if small { 20. } else { 24. }))
}

/// A push button `width` wide (`push_size` gives its own width): a symbol, words, or both, in the middle; the words
/// are cut when the width is less than they need. What it says to a screen reader is its words, or `said`.
#[allow(clippy::too_many_arguments)]
pub fn push_button(id: impl Into<ElementId>, symbol: Option<&'static str>, words: Option<SharedString>, said: Option<SharedString>, width: f32, small: bool, face: Face, on: bool, ink: &Ink) -> Stateful<Div> {
    let filled = on && ink.active && face != Face::Plain;
    let color = if filled { white() } else if on { ink.label } else { ink.tertiary };
    let size = if small { SUBHEADLINE } else { BODY };
    let made = button_shell(id, if face == Face::Default { Push::Default } else { Push::Plain }, on, ink)
        .w(px(width))
        .px(px(if small { 10. } else { 12. }))
        .gap(px(if small { 3. } else { 5. }))
        .text_color(color);
    let made = if small { made.h(px(20.)).rounded(px(5.)) } else { made };
    let made = match face {
        Face::Tint(tint) if filled => made.bg(tint),
        Face::On if filled => made.bg(ink.accent),
        // On, in a window that is not the key one.
        Face::On if on => made.bg(if ink.dark { white().opacity(0.25) } else { black().opacity(0.19) }),
        _ => made,
    };
    made.role(Role::Button)
        .aria_label(said.or_else(|| words.clone()).unwrap_or_default())
        .when(face == Face::On, |made| made.aria_toggled(Toggled::True))
        .children(symbol.map(|name| sf(name, size, color)))
        .children(words.map(|words| text(size).min_w_0().truncate().child(words)))
}

/// Which arrows a button with a menu has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrows {
    /// A pop-up button (`Picker`): it shows the value in use.
    UpDown,
    /// A button that pulls a menu down (`Menu`): it shows its title.
    Down,
}

/// The size of `menu_button` with words `words` points wide.
pub fn menu_button_size(words: f32, small: bool) -> Size<Pixels> {
    // Before the words 11, between them and the arrows 7 and 9, after the arrows 9: `popup`'s.
    size(px(words + if small { 38. } else { 46.5 }), px(if small { 20. } else { 24. }))
}

/// A pop-up or pull-down button `width` wide: the words at the left, cut when they are too long, the arrows at the
/// right.
pub fn menu_button(id: impl Into<ElementId>, words: impl Into<SharedString>, arrows: Arrows, width: f32, small: bool, on: bool, ink: &Ink) -> Stateful<Div> {
    let words: SharedString = words.into();
    let color = if on { ink.label } else { ink.tertiary };
    let made = popup_shell(id, ink).w(px(width)).justify_between().text_color(color);
    let made = if small { made.h(px(20.)).pl(px(10.)).pr(px(7.)).rounded(px(5.)) } else { made };
    let name = if arrows == Arrows::UpDown { "chevron.up.chevron.down" } else { "chevron.down" };
    made.role(if arrows == Arrows::UpDown { Role::ComboBox } else { Role::Button })
        .aria_label(words.clone())
        .when(!on, |made| made.bg(ink.fill.opacity(0.5)))
        .child(text(if small { SUBHEADLINE } else { BODY }).min_w_0().truncate().child(words))
        .child(div().flex_none().child(symbols::sf(Symbol::new(name, IconName::ChevronsUpDown), if small { 8. } else { 9. }, Weight::Semibold, color)))
}

/// A switch with a colour of the caller's when it is on (`.tint`) in the key window; `able` false: it cannot be
/// changed now, and is paler.
pub fn switch_of(id: impl Into<ElementId>, on: bool, tint: Option<Hsla>, able: bool, said: impl Into<SharedString>, ink: &Ink) -> Stateful<Div> {
    let accent = tint.filter(|_| ink.active).unwrap_or(ink.accent);
    // Unable: the track paler, the knob as it is (measured: 0.7 of the accent colour).
    let paler = |color: Hsla| if able { color } else { color.opacity(0.7) };
    switch_shell(id, on, &Ink { accent: paler(accent), tertiary: paler(ink.tertiary), fill: paler(ink.fill), ..*ink })
        .role(Role::Switch)
        .aria_label(said)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
}

/// A check box alone that a screen reader finds; the click is the caller's.
pub fn check(id: impl Into<ElementId>, on: bool, able: bool, said: impl Into<SharedString>, ink: &Ink) -> Stateful<Div> {
    div().id(id).flex_none().role(Role::CheckBox).aria_label(said).aria_toggled(if on { Toggled::True } else { Toggled::False }).child(tick(on, able, ink))
}

/// The width one part of a segmented control asks for its words (`small`: `.controlSize(.small)`). A control of the
/// regular size has parts of one width, the widest's; a small one may give each its own.
pub fn segment_width(words: f32, small: bool) -> f32 {
    words + if small { 18. } else { 24. }
}

/// A segmented control of parts as wide as `widths` says, whose words are cut when they are too long; none may be
/// chosen. The parts are the caller's to hear and to put in.
pub fn segments(id: &'static str, parts: &[SharedString], widths: &[f32], chosen: Option<usize>, small: bool, able: bool, ink: &Ink) -> (Div, Vec<Stateful<Div>>) {
    let made = parts
        .iter()
        .zip(widths)
        .enumerate()
        .map(|(index, (words, width))| {
            let on = chosen == Some(index);
            // The words are put in here: they are cut to the part's width.
            let part = if small { small_segment((id, index), None, None, on, ink) } else { segment_shell((id, index), "", on, ink) };
            part.w(px(*width))
                .px(px(6.))
                .role(Role::RadioButton)
                .aria_label(words.clone())
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .child(text(if small { SUBHEADLINE } else { BODY }).min_w_0().truncate().text_color(if on && ink.active { white() } else { ink.label }).child(words.clone()))
        })
        .collect();
    let track = if small { small_segment_track(ink) } else { segment_track(ink) };
    (track.w(px(widths.iter().sum::<f32>())).flex().when(!able, |track| track.opacity(0.5)), made)
}

/// A stepper whose halves may each be unable (an end of the range): that arrow is grey and does not answer.
pub fn stepper_of(up: impl Into<ElementId>, down: impl Into<ElementId>, able: (bool, bool), ink: &Ink) -> (Div, Stateful<Div>, Stateful<Div>) {
    let half = |id: ElementId, name: &'static str, said: &'static str, able: bool| {
        div()
            .id(id)
            .w_full()
            .h(px(11.))
            .flex()
            .items_center()
            .justify_center()
            .role(Role::Button)
            .aria_label(said)
            .child(sf(name, 7., if able { ink.label } else { ink.tertiary }))
            .when(able, |half| half.active(|half| half.opacity(0.6)))
    };
    let (frame, ..) = stepper("up", "down", ink);
    (frame, half(up.into(), "chevron.up", "Increment", able.0), half(down.into(), "chevron.down", "Decrement", able.1))
}

/// A progress bar (`ProgressView(value:)`) `width` wide: 8 points high, the part that is done in the accent colour
/// while the window is the key one. `value`: from 0 to 1.
pub fn progress(value: f32, width: f32, ink: &Ink) -> Stateful<Div> {
    let value = value.clamp(0., 1.);
    div()
        .id("progress")
        .role(Role::ProgressIndicator)
        .aria_numeric_value(f64::from(value))
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(1.)
        .flex_none()
        .w(px(width))
        .h(px(8.))
        .rounded_full()
        .overflow_hidden()
        .bg(ink.fill)
        .child(div().h_full().w(px(width * value)).rounded_full().bg(if ink.active { ink.accent } else { ink.secondary }))
}

/// How far the spinner of `turning` has turned.
struct Turning {
    step: usize,
    _task: Task<()>,
}

/// The spinner of an action that goes on (`ProgressView().controlSize(.small)`), 16 points: eight spokes, the
/// strength going round. It asks for a drawing ten times a second, not at every frame. (The pace is not measured.)
pub fn turning(id: impl Into<ElementId>, ink: &Ink, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    turning_of(id, SPINNER, ink, window, cx)
}

/// The same `side` points square: the system's mini one is 10, the regular one 32.
pub fn turning_of(id: impl Into<ElementId>, side: f32, ink: &Ink, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let scale = side / SPINNER;
    let id: ElementId = id.into();
    let state = window.use_keyed_state(id.clone(), cx, |_, cx| Turning {
        step: 0,
        _task: cx.spawn(async move |turning, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
                let gone = turning.update(cx, |turning: &mut Turning, cx| {
                    turning.step = (turning.step + 1) % 8;
                    cx.notify();
                });
                if gone.is_err() {
                    return;
                }
            }
        }),
    });
    let step = state.read(cx).step;
    let color = if ink.dark { white() } else { black() };
    div().id(id).flex_none().size(px(side)).role(Role::ProgressIndicator).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let center = bounds.center();
                for spoke in 0..8 {
                    // The strongest is the one the turn has reached; each one after it, against the clock, is weaker.
                    let age = (step + 8 - spoke) % 8;
                    let strength = 0.55 - 0.07 * age as f32;
                    let angle = spoke as f32 * std::f32::consts::FRAC_PI_4;
                    let along = |out: f32, across: f32| point(center.x + px(scale * (out * angle.sin() + across * angle.cos())), center.y + px(scale * (-out * angle.cos() + across * angle.sin())));
                    // From 3 to 8 points off the centre, 2 wide, its ends round.
                    let mut path = PathBuilder::fill();
                    path.move_to(along(4., -1.));
                    path.line_to(along(7., -1.));
                    path.arc_to(point(px(scale), px(scale)), px(0.), false, true, along(7., 1.));
                    path.line_to(along(4., 1.));
                    path.arc_to(point(px(scale), px(scale)), px(0.), false, true, along(4., -1.));
                    path.close();
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color.opacity(strength));
                    }
                }
            },
        )
        .size_full(),
    )
}

/// The box of a section of a grouped form without its rows, for a caller that places them itself.
pub fn group_shell(ink: &Ink) -> Div {
    div().rounded(px(10.)).bg(ink.group)
}

/// The line between two rows in such a box, a point high.
pub fn group_rule(ink: &Ink) -> Div {
    div().h(px(1.)).bg(ink.rule)
}

/// The thumb of a scroll bar for `view` points that show a part of `content`, scrolled by `at`: where it starts in the
/// view and how long it is (as `scrollbar` draws it). None when everything fits.
pub fn thumb(view: f32, content: f32, at: f32) -> Option<(f32, f32)> {
    let most = content - view;
    if most <= 0.5 || view <= 20. {
        return None;
    }
    let track = view - 6.;
    let long = (track * view / content).max(24.);
    Some((3. + (track - long) * (at / most).clamp(0., 1.), long))
}

/// How far the content is scrolled when that thumb starts at `top`.
pub fn thumb_offset(view: f32, content: f32, top: f32) -> f32 {
    let (Some((_, long)), most) = (thumb(view, content, 0.), content - view) else { return 0. };
    let room = view - 6. - long;
    if room <= 0. { 0. } else { ((top - 3.) / room).clamp(0., 1.) * most }
}

/// The scroll bar that can be used: its thumb is dragged, a press above or below it goes a page (10 points of the last
/// one stay). `view` high and 15 wide; the thumb is `scrollbar`'s. `scroll` gets how far the content is to be
/// scrolled. None when everything fits.
pub fn scroll_bar(id: impl Into<ElementId>, view: f32, content: f32, at: f32, ink: &Ink, scroll: impl Fn(f32, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) -> Option<Stateful<Div>> {
    let (top, long) = thumb(view, content, at)?;
    let id: ElementId = id.into();
    // Where in the thumb it was taken, while it is dragged.
    let held = window.use_keyed_state(id.clone(), cx, |_, _| std::rc::Rc::new(std::cell::Cell::new(None::<f32>))).read(cx).clone();
    let scroll = std::rc::Rc::new(scroll);
    let most = content - view;
    let bar = div().id(id).w(px(15.)).h(px(view)).occlude().child(div().absolute().top(px(top)).right(px(3.)).w(px(11.)).h(px(long)).rounded_full().bg(if ink.dark { rgb(0x8A8A8A) } else { rgb(0x7A7A7A) }));
    Some(
        bar.relative().child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let pressed = (held.clone(), scroll.clone());
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left || !bounds.contains(&event.position) {
                            return;
                        }
                        // The bar does not take the keys from what has them.
                        window.prevent_default();
                        cx.stop_propagation();
                        let y = f32::from(event.position.y - bounds.origin.y);
                        if y >= top && y < top + long {
                            pressed.0.set(Some(y - top));
                        } else {
                            let page = if y < top { 10. - view } else { view - 10. };
                            (pressed.1)((at + page).clamp(0., most), window, cx);
                        }
                    });
                    let moved = (held.clone(), scroll.clone());
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        let Some(grip) = moved.0.get().filter(|_| phase == DispatchPhase::Capture) else { return };
                        if event.pressed_button != Some(MouseButton::Left) {
                            moved.0.set(None);
                            return;
                        }
                        let y = f32::from(event.position.y - bounds.origin.y);
                        (moved.1)(thumb_offset(view, content, y - grip), window, cx);
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                        if phase == DispatchPhase::Capture {
                            held.set(None);
                        }
                    });
                },
            )
            .absolute()
            .size_full(),
        ),
    )
}

/// The thin bar of a Mac that shows scroll bars only while something scrolls: 7 points wide, drawn over the content;
/// `strength` from 1 to 0 while it fades. It is only looked at.
pub fn thin_bar(view: f32, content: f32, at: f32, strength: f32, ink: &Ink) -> Option<Div> {
    let (top, long) = thumb(view, content, at)?;
    let color = if ink.dark { white() } else { black() };
    Some(div().absolute().top(px(top)).right(px(3.)).w(px(7.)).h(px(long)).rounded_full().bg(color.opacity(0.43 * strength.clamp(0., 1.))))
}

/// The room between the frame of a text field and its words, at each side (`field`'s).
pub const FIELD_ROOM: f32 = 6.;

/// How far the ring of the keys reaches past a field's or an editor's frame (`field_frame`, `area_frame`): what cuts
/// off its content leaves that much round them.
pub const FIELD_RING: f32 = 3.;

/// The room round the words of an editor in its frame (`area_frame`): at the right also that of its scroll bar.
pub fn editor_room() -> Edges<Pixels> {
    Edges { top: px(6.), right: px(SCROLL_BAR + 3.), bottom: px(6.), left: px(FIELD_ROOM) }
}

/// How the words of a field are set, for `typing`.
#[derive(Clone, Debug)]
pub struct Typing {
    /// The face: none is the system's own.
    pub family: Option<&'static str>,
    pub size: f32,
    pub line: f32,
    pub align: TextAlign,
    /// Room round the words of a text of several lines, inside what scrolls.
    pub room: Edges<Pixels>,
    /// It holds a secret: it is a password field to a screen reader, and its value is told to no one. The state is
    /// to be a masked one (`InputState::masked`).
    pub secret: bool,
    pub able: bool,
    /// What a screen reader says of it; none: its placeholder.
    pub said: Option<SharedString>,
}

impl Default for Typing {
    fn default() -> Self {
        Typing { family: None, size: BODY, line: line(BODY), align: TextAlign::Left, room: Edges::default(), secret: false, able: true, said: None }
    }
}

/// What is typed in, without a frame: one line (`InputState`) or several (`TextareaState`), as large as the room it is
/// given. The kit's own `Input` takes its colours from the theme; this one takes them from `ink`, so it is right in a
/// window whose appearance is its own. The insertion point is in the accent colour and the selection in the system's,
/// as macOS 26 draws them; the menu of the right button is the system's, with the kit's lines.
pub fn typing<M: InputModeKind>(state: &Entity<gpui_kit::base::input::InputBaseState<M>>, look: Typing, ink: &Ink, cx: &mut App) -> Div {
    use gpui_kit::base::input::{EditorScrollbarContext, EditorScrollbarRenderer, InputAccessibility, InputEditorStyle};
    let grey = |light: u32, dark: u32| -> Hsla { rgb(if ink.dark { dark } else { light }).into() };
    let style = InputEditorStyle {
        foreground: ink.label,
        muted_foreground: ink.secondary,
        background: ink.field,
        // `selectedTextBackgroundColor`, and the unemphasized one.
        selection: if ink.active { grey(0xB3D7FF, 0x3F638B) } else { grey(0xDCDCDC, 0x464646) },
        caret: ink.accent,
        ..Default::default()
    };
    let bar = *ink;
    let several = state.read(cx).is_multi_line();
    let renderer: EditorScrollbarRenderer = std::rc::Rc::new(move |context: EditorScrollbarContext, window, cx| {
        use gpui_kit::base::ScrollbarHandle as _;
        let (view, content, at) = (f32::from(context.viewport_bounds().size.height), f32::from(context.content_size().height), -f32::from(context.offset().y));
        let kept = std::rc::Rc::new(context);
        let made = scroll_bar("editor-bar", view, content, at, &bar, move |to, window, _| {
            kept.set_offset(point(kept.offset().x, px(-to)));
            window.refresh();
        }, window, cx);
        div().size_full().flex().justify_end().children(made).into_any_element()
    });
    let weak = state.downgrade();
    let menu = std::rc::Rc::new(move |_: gpui_kit::base::input::NativeMenu, capabilities, position, window: &mut Window, cx: &mut App| {
        let misspelled = weak.upgrade().and_then(|state| state.read(cx).context_menu_misspelling(cx));
        let menu = spelling_context_menu(gpui_kit::component::native_menu::NativeMenu::new(), misspelled.as_ref());
        default_context_menu(menu, capabilities).show(position, window, cx);
    });
    state.update(cx, |state, cx| {
        state.set_editor_style(style);
        state.set_editor_paddings(if several { look.room } else { Edges::default() });
        state.set_disabled(!look.able, cx);
        state.set_text_align(look.align, cx);
        state.on_context_menu(menu);
        if several {
            state.set_scrollbar_renderer(Some(renderer));
        }
        let placeholder = Some(state.presentation().placeholder().clone()).filter(|words| !words.is_empty());
        let role = if look.secret { Role::PasswordInput } else if several { Role::MultilineTextInput } else { Role::TextInput };
        state.set_accessibility(InputAccessibility::new(Some(role)).with_label(look.said.clone().or_else(|| placeholder.clone())).with_placeholder(placeholder).with_value_exposed(!look.secret));
    });
    let press = state.clone();
    h_flex()
        .size_full()
        .min_w_0()
        .items_center()
        .font_family(look.family.unwrap_or(".SystemUIFont"))
        .text_size(px(look.size))
        .line_height(px(look.line))
        .text_color(ink.label)
        // A press beside the words (in the room round them) is a press in the field.
        .when(look.able, |field| {
            field.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !window.default_prevented() {
                    press.update(cx, |state, cx| state.focus(window, cx));
                    window.prevent_default();
                }
            })
        })
        .when(!look.able, |field| field.capture_any_mouse_down(|_, _, cx| cx.stop_propagation()))
        .child(state.clone())
}

// MARK: the controls untype studio needed besides (2026-12-29), measured on SwiftUI's own of macOS 27 at 2x

/// The size of the mini switch, the one a row of a grouped form has (`.controlSize(.mini)`).
pub const MINI_SWITCH: (f32, f32) = (36., 15.);

/// The mini switch, 36 x 15; its colours are `switch_of`'s.
pub fn mini_switch(id: impl Into<ElementId>, on: bool, able: bool, said: impl Into<SharedString>, ink: &Ink) -> Stateful<Div> {
    let track = if !on { ink.fill } else if ink.active { ink.accent } else { ink.tertiary };
    div()
        .id(id)
        .flex_none()
        .w(px(MINI_SWITCH.0))
        .h(px(MINI_SWITCH.1))
        .p(px(1.5))
        .rounded_full()
        .bg(if able { track } else { track.opacity(0.7 * track.a) })
        .role(Role::Switch)
        .aria_label(said)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .child(div().w(px(21.)).h(px(12.)).rounded_full().bg(white()).when(on, |knob| knob.ml(px(12.))).shadow(vec![BoxShadow { color: black().opacity(0.15), offset: point(px(0.), px(0.5)), blur_radius: px(1.5), spread_radius: px(0.), inset: false }]))
}

/// A segmented control of symbols (`Picker(.segmented)` whose parts are images), 24 high. The parts are the caller's
/// to hear and to put in; `said`: what a screen reader says of each.
pub fn symbol_segments(id: &'static str, symbols: &[(&'static str, SharedString)], chosen: Option<usize>, able: bool, ink: &Ink) -> (Div, Vec<Stateful<Div>>) {
    let parts = symbols
        .iter()
        .enumerate()
        .map(|(index, (name, said))| {
            let on = chosen == Some(index);
            segment_shell((id, index), "", on, ink)
                .w(px(SYMBOL_SEGMENT))
                .px(px(0.))
                .role(Role::RadioButton)
                .aria_label(said.clone())
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .child(sf(name, BODY, if on && ink.active { white() } else { ink.label }))
        })
        .collect();
    (segment_track(ink).flex().when(!able, |track| track.opacity(0.5)), parts)
}

/// The width of one part of `symbol_segments`.
pub const SYMBOL_SEGMENT: f32 = 31.5;

/// A slider's height, with the dots of its steps or without.
pub const SLIDER: f32 = 16.;
/// The knob's size; its centre goes from half its width inside one end of the track to as much inside the other.
const SLIDER_KNOB: (f32, f32) = (20., 16.);

/// The fraction of a slider `width` wide for a pointer `x` points from its left end.
pub fn slider_fraction(x: f32, width: f32) -> f64 {
    let room = (width - SLIDER_KNOB.0).max(1.);
    f64::from(((x - SLIDER_KNOB.0 / 2.) / room).clamp(0., 1.))
}

/// A slider (`Slider(value:in:step:)`), as wide as the room it is given: the track 6 high, the knob 20 x 16.
/// `fraction`: where the value is, from 0 to 1. `steps`: how many values it can take, each a dot under the track;
/// 0 for none. `on_change` hears the fraction under the pointer, on the press and while it is dragged, also outside
/// the slider; rounding to a step is the caller's, who knows the range.
#[allow(clippy::too_many_arguments)]
pub fn slider(id: impl Into<ElementId>, fraction: f64, steps: usize, able: bool, said: impl Into<SharedString>, ink: &Ink, on_change: impl Fn(f64, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id: ElementId = id.into();
    let held: Entity<bool> = window.use_keyed_state(ElementId::NamedChild(std::sync::Arc::new(id.clone()), "held".into()), cx, |_, _| false);
    let fraction = if fraction.is_finite() { fraction.clamp(0., 1.) } else { 0. };
    let ink = *ink;
    let hear = std::rc::Rc::new(on_change);
    div()
        .id(id)
        .role(Role::Slider)
        .aria_label(said)
        .aria_numeric_value(fraction)
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(1.)
        .w_full()
        .min_w(px(40.))
        .h(px(SLIDER))
        .when(!able, |made| made.opacity(0.5))
        .child(
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds: Bounds<Pixels>, hitbox, window, _| {
                    let (left, top, width) = (bounds.left(), bounds.top(), f32::from(bounds.size.width));
                    let room = (width - SLIDER_KNOB.0).max(0.);
                    let at = SLIDER_KNOB.0 / 2. + room * fraction as f32;
                    let middle = top + px(SLIDER_KNOB.1 / 2.);
                    let track = |from: f32, to: f32| Bounds::new(point(left + px(from), middle - px(3.)), size(px(to - from), px(6.)));
                    window.paint_quad(fill(track(0., width), ink.fill).corner_radii(px(3.)));
                    window.paint_quad(fill(track(0., at), if ink.active { ink.accent } else { ink.tertiary }).corner_radii(px(3.)));
                    if steps > 1 {
                        for step in 0..steps {
                            let x = SLIDER_KNOB.0 / 2. + room * step as f32 / (steps - 1) as f32;
                            let dot = Bounds::new(point(left + px(x - 1.), middle + px(6.)), size(px(2.), px(2.)));
                            window.paint_quad(fill(dot, ink.tertiary).corner_radii(px(1.)));
                        }
                    }
                    let knob = Bounds::new(point(left + px(at - SLIDER_KNOB.0 / 2.), top), size(px(SLIDER_KNOB.0), px(SLIDER_KNOB.1)));
                    let shadow = BoxShadow { color: black().opacity(0.18), offset: point(px(0.), px(0.5)), blur_radius: px(4.), spread_radius: px(0.), inset: false };
                    window.paint_drop_shadows(knob, Corners::all(px(SLIDER_KNOB.1 / 2.)), &[shadow]);
                    window.paint_quad(fill(knob, white()).corner_radii(px(SLIDER_KNOB.1 / 2.)));
                    if !able {
                        return;
                    }
                    let under = move |x: Pixels| slider_fraction(f32::from(x - left), width);
                    let (down, down_hear) = (held.clone(), hear.clone());
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                            down.update(cx, |held, _| *held = true);
                            // The press takes the keyboard from nobody.
                            window.prevent_default();
                            cx.stop_propagation();
                            down_hear(under(event.position.x), window, cx);
                        }
                    });
                    let (drag, drag_hear) = (held.clone(), hear.clone());
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase.bubble() && event.pressed_button == Some(MouseButton::Left) && *drag.read(cx) {
                            drag_hear(under(event.position.x), window, cx);
                        }
                    });
                    let up = held.clone();
                    window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                        if *up.read(cx) {
                            up.update(cx, |held, _| *held = false);
                        }
                    });
                },
            )
            .size_full(),
        )
}

/// The bar of an action whose end is not known (`ProgressView(value: nil)`): `progress`'s track with a band that goes
/// along it, as wide as the room it is given.
pub fn progress_sweep(id: impl Into<ElementId>, ink: &Ink) -> Stateful<Div> {
    let color = if ink.active { ink.accent } else { ink.secondary }.opacity(0.7);
    div().id(id).role(Role::ProgressIndicator).w_full().min_w(px(20.)).h(px(8.)).rounded_full().overflow_hidden().bg(ink.fill).relative().child(
        div().absolute().top_0().h_full().w(relative(0.4)).rounded_full().bg(color).with_animation("sweep", Animation::new(std::time::Duration::from_millis(1600)).repeat(), |band, at| {
            // Both ends stay in the track, so that they stay round.
            let (from, to) = ((1.4 * at - 0.4).max(0.), (1.4 * at).min(1.));
            band.left(relative(from)).w(relative((to - from).max(0.)))
        }),
    )
}

/// A ring that fills with what is done (`ProgressView(value:).progressViewStyle(.circular)`, small), `side` points
/// square (the system's small one: 16). `value`: from 0 to 1.
pub fn progress_ring(value: f32, side: f32, ink: &Ink) -> Stateful<Div> {
    let value = value.clamp(0., 1.);
    // The ends lie over the arc: a clear grey would show twice there.
    let (track, done) = (ink.fill, if ink.active { ink.accent } else { ink_of(ink.dark, false).secondary });
    div().id("ring").role(Role::ProgressIndicator).aria_numeric_value(f64::from(value)).aria_min_numeric_value(0.).aria_max_numeric_value(1.).flex_none().size(px(side)).child(
        canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window, _| {
                let thick = side * 0.3125;
                let out = (side - thick) / 2.;
                let center = bounds.center();
                // Short lines along the circle, from the top, with the clock.
                let mut arc = |upto: f32, color: Hsla| {
                    let parts = (48. * upto).ceil().max(1.) as usize;
                    let mut path = PathBuilder::stroke(px(thick));
                    for part in 0..=parts {
                        let (sin, cos) = (std::f32::consts::TAU * upto * part as f32 / parts as f32).sin_cos();
                        let to = point(center.x + px(out * sin), center.y - px(out * cos));
                        if part == 0 { path.move_to(to) } else { path.line_to(to) }
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                };
                arc(1., track);
                if value > 0. {
                    arc(value, done);
                    for angle in [0., std::f32::consts::TAU * value] {
                        let (sin, cos) = angle.sin_cos();
                        let end = Bounds::centered_at(point(center.x + px(out * sin), center.y - px(out * cos)), size(px(thick), px(thick)));
                        window.paint_quad(fill(end, done).corner_radii(px(thick / 2.)));
                    }
                }
            },
        )
        .size_full(),
    )
}

/// The value of a `Picker` in a row of a grouped form: no frame, the words, and the two arrows in a round button. The
/// press and its menu are the caller's.
pub fn row_popup(id: impl Into<ElementId>, words: impl Into<SharedString>, able: bool, ink: &Ink) -> Stateful<Div> {
    let words: SharedString = words.into();
    let color = if able { ink.label } else { ink.tertiary };
    h_flex()
        .id(id)
        .flex_none()
        .min_w_0()
        .h(px(21.5))
        .gap(px(12.))
        .pr(px(3.))
        .role(Role::ComboBox)
        .aria_label(words.clone())
        .text_color(color)
        .child(text(BODY).min_w_0().truncate().child(words))
        .child(div().flex_none().size(px(20.)).rounded_full().bg(ink.fill).flex().items_center().justify_center().child(symbols::sf(symbols::named("chevron.up.chevron.down"), 10., Weight::Bold, color)))
}

/// `progress` as wide as the room it is given.
pub fn progress_across(value: f32, ink: &Ink) -> Stateful<Div> {
    let value = value.clamp(0., 1.);
    progress(value, 0., ink).flex_1().w_full().relative().child(div().absolute().top_0().left_0().h_full().w(relative(value)).rounded_full().bg(if ink.active { ink.accent } else { ink.secondary }))
}

/// The search field of a sidebar (`.searchable` on macOS 26): a capsule 28 high, its fill hardly other than the ground
/// it stands on, a hairline round it. What is typed in is the caller's.
pub fn capsule_search_frame(focused: bool, ink: &Ink) -> Div {
    // Lines, not shadows: a shadow would show through the clear fill.
    let ring = || div().absolute().top(px(-3.)).left(px(-3.)).right(px(-3.)).bottom(px(-3.)).rounded_full().border_3().border_color(ink.accent.opacity(0.5));
    h_flex()
        .relative()
        .w_full()
        .h(px(28.))
        .rounded_full()
        .bg(if ink.dark { white().opacity(0.1) } else { white().opacity(0.35) })
        .border(px(0.5))
        .border_color(if ink.dark { white().opacity(0.16) } else { black().opacity(0.1) })
        .text_size(px(BODY))
        .text_color(ink.label)
        .pl(px(9.))
        .pr(px(8.))
        .gap(px(5.))
        .when(focused, |frame| frame.child(ring()))
        .child(div().flex_none().child(sf("magnifyingglass", BODY, ink.secondary)))
}

/// A popover drawn in the window (`.popover(isPresented:arrowEdge:)`), with its arrow at `anchor`, the control it
/// belongs to (window coordinates): under it, or over it when `above`. It stays inside the window. This is
/// its card: put the content in it, hear on it what closes it (a press outside, Escape), and give it to
/// `popover_over`. For the system's own popover see `kept::Popover`.
pub fn popover_card(id: impl Into<ElementId>, ink: &Ink) -> Stateful<Div> {
    div()
        .id(id)
        .occlude()
        .rounded(px(12.))
        .bg(popover_fill(ink))
        .border_1()
        .border_color(popover_edge(ink))
        .shadow_lg()
        .text_size(px(BODY))
        .line_height(px(line(BODY)))
        .text_color(ink.label)
}

fn popover_fill(ink: &Ink) -> Hsla {
    rgb(if ink.dark { 0x2C2C2C } else { 0xF4F4F4 }).into()
}

fn popover_edge(ink: &Ink) -> Hsla {
    if ink.dark { white().opacity(0.16) } else { black().opacity(0.14) }
}

/// Puts a `popover_card` at its place over the window, and its arrow.
pub fn popover_over(anchor: Bounds<Pixels>, above: bool, card: impl IntoElement, ink: &Ink) -> AnyElement {
    /// How far the card stands from the control: the arrow's height and a little room.
    const AWAY: f32 = 12.;
    const ARROW: (f32, f32) = (22., 10.);
    let (fill, edge) = (popover_fill(ink), popover_edge(ink));
    let (y, toward) = if above { (anchor.top() - px(AWAY), 1.) } else { (anchor.bottom() + px(AWAY), -1.) };
    let place = anchored()
        .position(point(anchor.center().x, y))
        .anchor(if above { Anchor::BottomCenter } else { Anchor::TopCenter })
        .snap_to_window_with_margin(px(8.))
        .child(
            div().relative().child(card).child(
                canvas(
                    |_, _, _| (),
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        // Where the control is, but not nearer to a corner than its round takes.
                        let room = px(12. + ARROW.0 / 2.);
                        let x = anchor.center().x.max(bounds.left() + room).min(bounds.right() - room);
                        let base = if above { bounds.bottom() - px(1.) } else { bounds.top() + px(1.) };
                        let half = px(ARROW.0 / 2.);
                        let tip = point(x, base + px(toward * ARROW.1));
                        let mut inside = PathBuilder::fill();
                        inside.move_to(point(x - half, base));
                        inside.curve_to(tip, point(x - px(4.), base + px(toward * 1.)));
                        inside.curve_to(point(x + half, base), point(x + px(4.), base + px(toward * 1.)));
                        inside.close();
                        if let Ok(path) = inside.build() {
                            window.paint_path(path, fill);
                        }
                        let mut line = PathBuilder::stroke(px(1.));
                        line.move_to(point(x - half, base));
                        line.curve_to(tip, point(x - px(4.), base + px(toward * 1.)));
                        line.curve_to(point(x + half, base), point(x + px(4.), base + px(toward * 1.)));
                        if let Ok(path) = line.build() {
                            window.paint_path(path, edge);
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            ),
        );
    deferred(place).with_priority(2).into_any_element()
}
