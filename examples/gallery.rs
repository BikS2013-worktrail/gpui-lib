//! A window with every piece of the library, for looking at them: `cargo run --example gallery`.

use gpui_kit::assets::IconName;
use gpui_kit::base::Root;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use gpui_lib::chrome::{self, Entry, Hairline as _};
use gpui_lib::symbols::{self, Symbol, Weight};
use gpui_lib::{hint, icons, looks, menu};
use std::cell::Cell;
use std::rc::Rc;

actions!(gallery, [Chosen, Other]);

const SYMBOLS: [Symbol; 6] = [
    Symbol::new("arrow.clockwise", IconName::RefreshCw),
    Symbol::new("sidebar.left", IconName::PanelLeft),
    Symbol::new("magnifyingglass", IconName::Search),
    Symbol::new("envelope", IconName::Mail),
    Symbol::new("gearshape", IconName::Settings),
    Symbol::new("trash", IconName::Trash),
];

struct Gallery {
    focus: FocusHandle,
    said: SharedString,
    picker: chrome::Place,
    pull: chrome::Place,
}

fn lines() -> Vec<Entry> {
    vec![
        Entry::Header("Order".into()),
        Entry::item("By Name", Box::new(Chosen)).checked(true).symbol("textformat"),
        Entry::item("By Date", Box::new(Other)).subtitle("Newest first").symbol("calendar"),
        Entry::Separator,
        Entry::item("Not Now", Box::new(Other)).disabled(true),
        Entry::Sub { label: "More".into(), entries: vec![Entry::item("Other", Box::new(Other)).help("Something else")] },
    ]
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        menu::home(window, &self.focus, cx);
        let (label, secondary) = (looks::system::label(cx), looks::system::secondary(cx));
        let accent = symbols::accent(gpui_kit::blue());
        let heading = |words: &'static str| div().text_size(px(11.)).text_color(secondary).child(words);
        let (picker, pull) = (self.picker.clone(), self.pull.clone());
        v_flex()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Chosen, _, cx| {
                this.said = "By Name".into();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &Other, _, cx| {
                this.said = "another line".into();
                cx.notify();
            }))
            .size_full()
            .bg(looks::system::window(cx))
            .text_color(label)
            // The title bar: glass buttons and a capsule of symbol buttons.
            .child(
                h_flex()
                    .h(px(chrome::BAR))
                    .pl(px(86.))
                    .pr(px(12.))
                    .gap(px(8.))
                    .hairline_b(looks::system::separator(cx))
                    .child(chrome::glass_button("refresh", "Refresh", "Reads everything again", SYMBOLS[0], cx))
                    .child(chrome::glass_button("side", "Side Bar", "Hides or shows the side bar", SYMBOLS[1], cx))
                    .child(div().flex_1())
                    .child(chrome::glass(cx).px(px(4.)).children(SYMBOLS[2..].iter().enumerate().map(|(at, symbol)| chrome::bar_button(["search", "mail", "settings", "trash"][at], symbol.system, symbol.system, *symbol, label, cx)))),
            )
            .child(
                v_flex()
                    .p(px(20.))
                    .gap(px(14.))
                    .child(heading("SF SYMBOLS: regular, medium, semibold, bold; then the accent colour"))
                    .child(
                        h_flex()
                            .gap(px(14.))
                            .children([Weight::Regular, Weight::Medium, Weight::Semibold, Weight::Bold].map(|weight| symbols::sf(SYMBOLS[3], 17., weight, label)))
                            .children(SYMBOLS.iter().map(|symbol| symbols::framed(*symbol, 15., Weight::Regular, accent, 24.)))
                            // By its name alone, as the controls take theirs: the icon is the table's (`main`).
                            .child(symbols::framed(symbols::named("paperclip"), 15., Weight::Regular, accent, 24.))
                            .children(["pdf", "xlsx", "eml"].iter().filter_map(|kind| symbols::file_icon(kind, 20.)))
                            .child(icons::icon(icons::of_file("a.xlsx"))),
                    )
                    .child(heading("BUTTONS OF A PAGE"))
                    .child(h_flex().gap(px(8.)).child(chrome::page_button("plain", "Cancel", false, cx)).child(chrome::page_button("prominent", "Done", true, cx)))
                    .child(heading("THE SYSTEM'S MENUS: pulled down, a pop-up button's, and by the right button"))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(chrome::page_button("pull", "Menu", false, cx).relative().child(chrome::kept(pull.clone())).on_click(move |_, window, cx| chrome::show_menu(lines(), chrome::under(pull.get()), window, cx)))
                            .child(chrome::page_button("picker", "By Name", false, cx).relative().child(chrome::kept(picker.clone())).on_click(move |_, window, cx| chrome::show_picker(lines(), chrome::picker_at(picker.get()), window, cx)))
                            .child(
                                div()
                                    .id("right")
                                    .px(px(10.))
                                    .py(px(4.))
                                    .rounded(px(6.))
                                    .hairline(looks::system::separator(cx))
                                    .child("Right-click here")
                                    .on_mouse_down(MouseButton::Right, |event, window, cx| chrome::show_small_menu(lines(), event.position, window, cx)),
                            )
                            .child(div().text_color(secondary).child(format!("chosen: {}", self.said))),
                    )
                    .child(heading("HINT AND HAIRLINES"))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(hint::hint(div().id("hinted").px(px(10.)).py(px(4.)).rounded(px(6.)).hairline(looks::system::separator(cx)).child("Rest the pointer here"), "The application's own hint, after 450 ms"))
                            .child(div().w(px(120.)).h(px(20.)).hairline_b(label))
                            .child(div().w(px(20.)).h(px(20.)).hairline_r(label)),
                    )
                    .child(heading("THE SYSTEM'S COLOURS: label, secondary, tertiary, quaternary, separator"))
                    .child(h_flex().gap(px(8.)).children([looks::system::label(cx), secondary, looks::system::tertiary(cx), looks::system::quaternary(cx), looks::system::separator(cx)].map(|color| div().size(px(22.)).rounded(px(5.)).bg(color)))),
            )
    }
}

fn main() {
    symbols::stand_ins_by_name(|name| (name == "paperclip").then_some(IconName::Paperclip));
    gpui_kit::application().with_assets(icons::AppAssets).run(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(760.), px(440.)), cx))),
            titlebar: Some(TitlebarOptions { title: Some("gpui-lib".into()), appears_transparent: true, traffic_light_position: Some(point(px(19.), px(18.))) }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            let view = cx.new(|cx| Gallery { focus: cx.focus_handle(), said: "nothing yet".into(), picker: Rc::new(Cell::new(Bounds::default())), pull: Rc::new(Cell::new(Bounds::default())) });
            cx.new(|cx| Root::new(view, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
