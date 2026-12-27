//! The library's pieces in a window without a screen (the kit's test support): drawn, found, clicked, and the
//! system's menu read as it was asked for.

use gpui_kit::assets::IconName;
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, WindowHandle, actions, div, point, px, size};
use gpui_lib::chrome::{self, Entry, Hairline as _};
use gpui_lib::symbols::Symbol;
use gpui_lib::{hint, icons, looks, menu, testing};

actions!(pieces, [Refresh, ByName, ByDate]);

const REFRESH: Symbol = Symbol::new("arrow.clockwise", IconName::RefreshCw);
const SEARCH: Symbol = Symbol::new("magnifyingglass", IconName::Search);

struct Page {
    clicks: usize,
    heard: Vec<&'static str>,
    focus: FocusHandle,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        menu::home(window, &self.focus, cx);
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|page, _: &ByName, _, _| page.heard.push("name")))
            .on_action(cx.listener(|page, _: &ByDate, _, _| page.heard.push("date")))
            .size_full()
            .child(chrome::glass_button("refresh", "Refresh", "Reads everything again", REFRESH, cx).on_click(cx.listener(|page, _, _, _| page.clicks += 1)))
            .child(chrome::glass(cx).child(chrome::bar_button("search", "Search", "Finds a word", SEARCH, looks::system::label(cx), cx)))
            .child(chrome::page_button("done", "Done", true, cx).on_click(cx.listener(|page, _, _, _| page.clicks += 10)))
            .child(chrome::page_button("sort", "Sort", false, cx).on_click(|_, window, cx| {
                let lines = vec![
                    Entry::Header("Order".into()),
                    Entry::item("By Name", Box::new(ByName)).checked(true).symbol("textformat"),
                    Entry::item("By Date", Box::new(ByDate)).subtitle("Newest first"),
                    Entry::Separator,
                    Entry::item("Refresh", Box::new(Refresh)).disabled(true),
                    Entry::Sub { label: "More".into(), entries: vec![Entry::item("By Date", Box::new(ByDate))] },
                ];
                chrome::show_picker(lines, point(px(10.), px(10.)), window, cx);
            }))
            .child(hint::hint(div().id("hinted").w(px(40.)).h(px(10.)).hairline(looks::system::separator(cx)), "A word about it"))
    }
}

fn open(cx: &mut TestAppContext) -> (WindowHandle<Root>, Entity<Page>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
    });
    let mut page = None;
    let window = cx.open_window(size(px(500.), px(400.)), |window, cx| {
        let view = cx.new(|cx| Page { clicks: 0, heard: Vec::new(), focus: cx.focus_handle() });
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    (window, page.unwrap())
}

#[gpui_kit::test]
fn the_title_bars_pieces_are_drawn_at_their_sizes_and_heard(cx: &mut TestAppContext) {
    let (window, page) = open(cx);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        let refresh = window.find("refresh");
        assert_eq!(format!("{:?}", refresh.label()), format!("{:?}", Some("Refresh")));
        assert_eq!((f32::from(refresh.bounds().size.width), f32::from(refresh.bounds().size.height)), (37., chrome::GLASS));
        let search = window.find("search");
        assert_eq!((f32::from(search.bounds().size.width), f32::from(search.bounds().size.height)), (chrome::CELL, chrome::GLASS));
        assert_eq!(f32::from(window.find("done").bounds().size.height), 24.);
        window.click("refresh", cx);
        window.click("done", cx);
        assert!(testing::seen(window).contains("Refresh"));
    })
    .unwrap();
    cx.update(|cx| assert_eq!(page.read(cx).clicks, 11));
}

#[gpui_kit::test]
fn a_menu_is_kept_as_it_was_asked_for_and_its_line_reaches_the_window(cx: &mut TestAppContext) {
    let (window, page) = open(cx);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("sort", cx);
    })
    .unwrap();
    cx.update(|cx| {
        assert_eq!(testing::menu_lines(cx), ["§ Order", "✓ By Name", "By Date / Newest first", "—", "Refresh (off)", "More ▸ By Date"]);
        let asked = cx.global::<menu::Asked>();
        // A pop-up button's menu opens with the line in use over the button.
        assert_eq!(asked.over, Some(1));
        assert_eq!(asked.symbols, [("By Name".to_string(), "textformat")]);
        assert!(asked.actions[4].is_none(), "a line that is off cannot be chosen");
    });
    let action = cx.update(|cx| testing::menu_action(cx, "By Date / Newest first"));
    cx.update_window(window.into(), |_, window, cx| menu::dispatch(action, None, window, cx)).unwrap();
    cx.run_until_parked();
    cx.update(|cx| assert_eq!(page.read(cx).heard, ["date"]));
}

#[gpui_kit::test]
fn the_type_is_the_systems_at_its_sizes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
        let theme = gpui_kit::component::theme::Theme::global(cx);
        assert_eq!((theme.font_size, theme.mono_font_size), (px(looks::BODY), px(looks::MONO)));
        assert_eq!(theme.font_family.as_ref(), ".SystemUIFont");
    });
}

#[test]
fn a_file_has_the_icon_of_its_kind() {
    assert_eq!(icons::of_file("Budget.XLSX"), IconName::FileSpreadsheet);
    assert_eq!(icons::of_file("talk.key"), IconName::Presentation);
    assert_eq!(icons::of_file("note"), IconName::FileText);
}

#[test]
fn a_line_copied_says_the_same() {
    let line = Entry::item("Open", Box::new(Refresh)).checked(true).subtitle("In a new window").help("Opens it");
    assert_eq!(chrome::said(&[line.again()]), chrome::said(&[line]));
}

/// A symbol given by its name alone gets the icon of the application's table; a dashed circle without a table, and
/// for a name the table lacks.
#[test]
fn a_symbol_by_name_takes_the_applications_icon() {
    use gpui_lib::symbols;
    assert_eq!(symbols::named("paperclip"), Symbol::new("paperclip", IconName::CircleDashed));
    symbols::stand_ins_by_name(|name| match name {
        "paperclip" => Some(IconName::Paperclip),
        _ => None,
    });
    assert_eq!(symbols::named("paperclip"), Symbol::new("paperclip", IconName::Paperclip));
    assert_eq!(symbols::named("no.such.symbol"), Symbol::new("no.such.symbol", IconName::CircleDashed));
    // The table is given once: a second one changes nothing.
    symbols::stand_ins_by_name(|_| Some(IconName::Trash));
    assert_eq!(symbols::named("paperclip"), Symbol::new("paperclip", IconName::Paperclip));
}
