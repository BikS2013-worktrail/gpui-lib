//! The system menus and the small pieces of a window's frame: the lines of a
//! menu (`Entry`), how a menu is shown, the glass of the toolbar, the hairline borders and the help of a control.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use crate::looks::system;
use crate::symbols::{Symbol, Weight, sf};


/// The side bar's row of buttons and the node's toolbar are this high (the title bar of a window with a toolbar).
pub const BAR: f32 = 52.;
/// A glass button or capsule of the title bar is this high.
pub const GLASS: f32 = 36.;
/// A symbol button inside the toolbar's capsule takes this much of it.
pub const CELL: f32 = 36.;
/// The search field's own width (`.frame(width: 200)`).
pub const SEARCH_FIELD: f32 = 200.;
/// The search item: its padding (10 + 10), the magnifier, the gap and the field.
pub const SEARCH_ITEM: f32 = 10. + 15. + 6. + SEARCH_FIELD + 8.5;

/// One line of a menu: what a test reads, and what the system's menu is made of.
pub enum Entry {
    Item { label: String, action: Box<dyn Action>, disabled: bool, checked: bool, symbol: Option<&'static str>, subtitle: Option<String>, help: Option<String> },
    Separator,
    /// The heading of a section (`Section("…")`): small grey words that cannot be chosen.
    Header(String),
    Sub { label: String, entries: Vec<Entry> },
}

impl Entry {
    pub fn item(label: impl Into<String>, action: Box<dyn Action>) -> Entry {
        Entry::Item { label: label.into(), action, disabled: false, checked: false, symbol: None, subtitle: None, help: None }
    }

    pub fn disabled(mut self, off: bool) -> Entry {
        if let Entry::Item { disabled, .. } = &mut self {
            *disabled = off;
        }
        self
    }

    pub fn checked(mut self, on: bool) -> Entry {
        if let Entry::Item { checked, .. } = &mut self {
            *checked = on;
        }
        self
    }

    /// The SF Symbol before the line's words (`Label(_, systemImage:)` in a menu).
    pub fn symbol(mut self, name: &'static str) -> Entry {
        if let Entry::Item { symbol, .. } = &mut self {
            *symbol = Some(name);
        }
        self
    }

    /// The second, smaller line under the words (`Label { Text; Text }` in a menu).
    pub fn subtitle(mut self, words: impl Into<String>) -> Entry {
        if let Entry::Item { subtitle, .. } = &mut self {
            *subtitle = Some(words.into());
        }
        self
    }

    /// The same line once more (a menu is shown from a copy of its lines).
    pub fn again(&self) -> Entry {
        match self {
            Entry::Item { label, action, checked, disabled, symbol, subtitle, help } => Entry::Item { label: label.clone(), action: action.boxed_clone(), checked: *checked, disabled: *disabled, symbol: *symbol, subtitle: subtitle.clone(), help: help.clone() },
            Entry::Sub { label, entries } => Entry::Sub { label: label.clone(), entries: entries.iter().map(Entry::again).collect() },
            Entry::Header(words) => Entry::Header(words.clone()),
            Entry::Separator => Entry::Separator,
        }
    }

    /// What the line says when the pointer rests on it (`.help`).
    pub fn help(mut self, words: impl Into<String>) -> Entry {
        if let Entry::Item { help, .. } = &mut self {
            *help = Some(words.into());
        }
        self
    }
}

/// The lines of a menu as text, for a test: "—" a separator, "(off)" a disabled line, "✓" a checked one, "§" the
/// heading of a section, a second line after " / ", and a submenu's lines after its name.
pub fn said(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| match entry {
            Entry::Separator => "—".to_string(),
            Entry::Header(words) => format!("§ {words}"),
            Entry::Item { label, disabled, checked, subtitle, .. } => format!("{}{label}{}{}", if *checked { "✓ " } else { "" }, subtitle.as_ref().map(|words| format!(" / {words}")).unwrap_or_default(), if *disabled { " (off)" } else { "" }),
            Entry::Sub { label, entries } => format!("{label} ▸ {}", said(entries).join(" | ")),
        })
        .collect()
}

/// The symbols of a menu's lines, for a test: the line's words and its SF Symbol, for the lines that have one.
pub fn symbols(entries: &[Entry]) -> Vec<(String, &'static str)> {
    entries
        .iter()
        .flat_map(|entry| match entry {
            Entry::Item { label, symbol: Some(symbol), .. } => vec![(label.clone(), *symbol)],
            Entry::Sub { entries, .. } => symbols(entries),
            _ => Vec::new(),
        })
        .collect()
}

/// Shows a menu at a place of the window: the system's own menu, as SwiftUI's `Menu` and `.contextMenu`.
pub fn show_menu(entries: Vec<Entry>, at: gpui_kit::Point<Pixels>, window: &mut Window, cx: &mut App) {
    crate::menu::show(entries, at, None, None, window, cx);
}

/// The menu of a small control (`.controlSize(.small)`): the system's menu in its small size.
pub fn show_small_menu(entries: Vec<Entry>, at: gpui_kit::Point<Pixels>, window: &mut Window, cx: &mut App) {
    crate::menu::show(entries, at, None, Some(SMALL_MENU), window, cx);
}

/// The size of the words in the menu of a small control.
pub const SMALL_MENU: f32 = 11.;

/// Shows the menu of a pop-up button (`Picker`, `.menu` style): the line in use (the checked one) stands over the
/// button, whose top left corner is `at`.
pub fn show_picker(entries: Vec<Entry>, at: gpui_kit::Point<Pixels>, window: &mut Window, cx: &mut App) {
    let over = entries.iter().position(|entry| matches!(entry, Entry::Item { checked: true, .. }));
    crate::menu::show(entries, at, over, None, window, cx);
}

/// Where a pop-up button was drawn in this frame: its menu opens over it.
pub type Place = std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>;

/// A child that keeps where its parent (which must be `relative`) is drawn.
pub fn kept(place: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(move |bounds, _, _| place.set(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// Where the menu of a button that pulls one down is opened (`Menu`): under the button, from its left edge.
pub fn under(button: Bounds<Pixels>) -> gpui_kit::Point<Pixels> {
    point(button.left() - px(UNDER_LEFT), button.bottom() + px(UNDER))
}

/// How far under its button a pulled-down menu begins, and how far left of its edge: measured in pictures of the
/// Swift app's "Hidden" menu, whose card begins 5 points left of the button and 2 under it (the system draws the
/// card half a point left of and 5 points above the place it is given).
pub const UNDER: f32 = 7.;
pub const UNDER_LEFT: f32 = 5.5;

/// Where a pop-up button's menu is opened so that the line in use stands over the button's own words: the menu's
/// line starts a little left of and above the button's corner (its check mark's column is left of the symbol).
pub fn picker_at(button: Bounds<Pixels>) -> gpui_kit::Point<Pixels> {
    point(button.left() - px(PICKER_LEFT), button.top() - px(PICKER_UP))
}

/// How far left of the button, and above it, the line of the menu begins (measured in pictures of the Swift app).
pub const PICKER_LEFT: f32 = 16.;
pub const PICKER_UP: f32 = 0.;

/// The row whose menu is open: the system's list rings it while the menu stands (and draws no selection fill on it).
#[derive(Default)]
pub struct MenuOpen(pub Option<SharedString>);

impl Global for MenuOpen {}

/// Whether `row`'s menu is open now.
pub fn menu_open_on(row: &str, cx: &App) -> bool {
    cx.try_global::<MenuOpen>().is_some_and(|open| open.0.as_deref() == Some(row))
}

/// Shows the menu of a row, which is ringed until the menu is put away.
pub fn show_menu_on(row: impl Into<SharedString>, entries: Vec<Entry>, at: gpui_kit::Point<Pixels>, window: &mut Window, cx: &mut App) {
    if watch_menu_end(cx) {
        cx.set_global(MenuOpen(Some(row.into())));
        cx.refresh_windows();
    }
    crate::menu::show(entries, at, None, None, window, cx);
}

/// Hears once that the system's menu stopped tracking (an item chosen, or put away), and takes the ring off.
/// False where that cannot be heard: then no ring is drawn, since nothing would take it off.
#[cfg(target_os = "macos")]
fn watch_menu_end(cx: &mut App) -> bool {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use std::cell::Cell;
    use std::rc::Rc;
    let later = cx.to_async();
    let token: Rc<Cell<Option<Retained<AnyObject>>>> = Rc::default();
    let held = token.clone();
    let block = block2::RcBlock::new(move |_note: *mut AnyObject| {
        if let Some(observer) = held.take() {
            unsafe {
                let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
                let _: () = msg_send![center, removeObserver: &*observer];
            }
        }
        // Not inside the notification: the application may be in the middle of something of its own.
        later
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    cx.set_global(MenuOpen(None));
                    cx.refresh_windows();
                });
            })
            .detach();
    });
    unsafe {
        let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
        let name = objc2_foundation::NSString::from_str("NSMenuDidEndTrackingNotification");
        let nothing: *const AnyObject = std::ptr::null();
        let observer: Option<Retained<AnyObject>> = msg_send![center, addObserverForName: &*name, object: nothing, queue: nothing, usingBlock: &*block];
        let heard = observer.is_some();
        token.set(observer);
        heard
    }
}

#[cfg(not(target_os = "macos"))]
fn watch_menu_end(_: &mut App) -> bool {
    false
}

/// A width of half a point for a border: the hairline macOS draws.
pub trait Hairline: Styled + Sized {
    fn hairline(mut self, color: Hsla) -> Self {
        self.style().border_widths = EdgesRefinement { top: Some(px(0.5).into()), right: Some(px(0.5).into()), bottom: Some(px(0.5).into()), left: Some(px(0.5).into()) };
        self.border_color(color)
    }

    fn hairline_b(mut self, color: Hsla) -> Self {
        self.style().border_widths = EdgesRefinement { top: Some(px(0.).into()), right: Some(px(0.).into()), bottom: Some(px(0.5).into()), left: Some(px(0.).into()) };
        self.border_color(color)
    }

    fn hairline_r(mut self, color: Hsla) -> Self {
        self.style().border_widths = EdgesRefinement { top: Some(px(0.).into()), right: Some(px(0.5).into()), bottom: Some(px(0.).into()), left: Some(px(0.).into()) };
        self.border_color(color)
    }

    fn hairline_t(mut self, color: Hsla) -> Self {
        self.style().border_widths = EdgesRefinement { top: Some(px(0.5).into()), right: Some(px(0.).into()), bottom: Some(px(0.).into()), left: Some(px(0.).into()) };
        self.border_color(color)
    }
}

impl<T: Styled + Sized> Hairline for T {}

/// The glass of a button or capsule of the title bar: a light fill, a hairline and a soft shadow. (The system's
/// glass also bends what is under it; here there is only the window's own fill under it.)
pub fn glass(cx: &App) -> Div {
    div()
        .h(px(GLASS))
        .flex()
        .flex_none()
        .items_center()
        .rounded_full()
        .bg(system::glass(cx))
        .hairline(system::glass_edge(cx))
        .shadow(vec![BoxShadow { color: black().opacity(0.12), offset: point(px(0.), px(2.)), blur_radius: px(8.), spread_radius: px(0.), inset: false }])
}

/// A word about a control when the pointer rests on it (SwiftUI's `.help`).
pub fn help<E: StatefulInteractiveElement>(element: E, text: impl Into<SharedString>) -> E {
    let text: SharedString = text.into();
    element.tooltip(move |window, cx| crate::hint::build(text.clone(), window, cx))
}

/// A button of the title bar that is one symbol in a glass circle (the side bar's "refresh" and its toggle).
pub fn glass_button(id: &'static str, label: &'static str, hint: impl Into<SharedString>, symbol: Symbol, cx: &App) -> crate::Seen {
    let ink = system::label(cx);
    help(
        glass(cx)
            .w(px(37.))
            .justify_center()
            .child(sf(symbol, 16., Weight::Regular, ink))
            .id(id)
            .test_support()
            .aria_label(label)
            .cursor_pointer()
            // In the title bar a press would start moving the window: a button takes it.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default()),
        hint,
    )
}

/// A symbol button inside the toolbar's capsule.
pub fn bar_button(id: &'static str, label: &'static str, hint: impl Into<SharedString>, symbol: Symbol, color: Hsla, cx: &App) -> crate::Seen {
    let hover = system::quaternary(cx);
    help(
        div()
            .id(id)
            .test_support()
            .aria_label(label)
            .w(px(CELL))
            .h(px(GLASS))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .child(div().size(px(30.)).flex().items_center().justify_center().rounded_full().hover(move |style| style.bg(hover)).child(sf(symbol, 15., Weight::Regular, color)))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default()),
        hint,
    )
}


/// A button as the system draws one in a page (`Button`, `.buttonStyle(.borderedProminent)` when `prominent`).
pub fn page_button(id: impl Into<ElementId>, label: impl Into<SharedString>, prominent: bool, cx: &App) -> crate::Seen {
    let label: SharedString = label.into();
    let accent = crate::symbols::accent(cx.theme().blue);
    div()
        .id(id)
        .test_support()
        .aria_label(label.clone())
        .h(px(24.))
        .px(px(12.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(13.))
        .cursor_pointer()
        .map(|button| {
            if prominent {
                button.bg(accent).text_color(white()).hover(move |style| style.bg(accent.opacity(0.9)))
            } else {
                let (fill, over) = (system::quaternary(cx), system::quaternary(cx).opacity(0.16));
                button.bg(fill).text_color(system::label(cx)).hover(move |style| style.bg(over))
            }
        })
        .child(label)
}

