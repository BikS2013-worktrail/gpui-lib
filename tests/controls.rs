//! The three families of controls in a window without a screen: each is drawn at the size it was measured at, says
//! what a test reads of it, and hears a click.

use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, InteractiveElement as _, ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, WindowHandle, div, px, size};
use gpui_lib::{form, kit, looks, sheet};

struct Page {
    clicks: usize,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (ink, look) = (sheet::ink(window, cx), form::look(cx));
        let (bar, parts) = sheet::segmented("s-way", &["One", "Two"], 1, &ink);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            // The controls the applications drew themselves until 2026-12-27.
            .child(sheet::button_with("n-with", Some("paperplane"), "Send", true, false, sheet::Push::Plain, true, &ink))
            .child(sheet::button_with("n-with-small", None, "More", false, true, sheet::Push::Plain, true, &ink))
            .child(sheet::symbol_button("n-symbol", "arrow.clockwise", "Reload", 37., false, true, &ink))
            .child(sheet::radio("n-radio", true, "Compact", &ink))
            .child({
                let (frame, up, down) = sheet::stepper("n-up", "n-down", &ink);
                frame.child(up.test_support()).child(down.test_support())
            })
            .child(sheet::small_segment_track(&ink).child(sheet::small_segment("n-part", None, Some("Text".into()), true, &ink).test_support()))
            .child(sheet::bar_toggle("n-toggle", true, 22., &ink).test_support())
            .child(sheet::fold_handle("n-fold", "chevron.left", &ink).test_support())
            .child(sheet::search_frame(26., false, &ink).id("n-search").test_support().w(px(200.)))
            // macOS 26, a sheet's.
            .child(sheet::button("s-ok", "OK", sheet::Push::Default, true, &ink).on_click(cx.listener(|page, _, _, _| page.clicks += 1)))
            .child(sheet::small_button("s-small", "More", true, &ink))
            .child(sheet::checkbox("s-check", true, "Keep", true, &ink))
            .child(sheet::popup("s-popup", None, "Newest", &ink))
            .child(bar.children(parts))
            .child(div().w(px(260.)).child(sheet::answer("s-answer", "Remove", sheet::Answer::Destructive, &ink)))
            .child(sheet::alert_card("s-alert", "Remove it?", Some("It goes to the trash.".into()), Vec::new(), Vec::new(), &ink))
            // macOS 26, a grouped form's.
            .child(form::button("f-ok", "Save", true, &look).on_click(cx.listener(|page, _, _, _| page.clicks += 10)))
            .child(form::switch("f-switch", true, "Sync", &look))
            .child(form::checkbox("f-check", false, "Show", &look))
            .child(form::link("f-link", "Open", form::CALLOUT, &look))
            // Under the names Fixer calls them by.
            .child(kit::push_text("k-ok", "OK", cx).test_support().on_click(cx.listener(|page, _, _, _| page.clicks += 100)))
            .child(kit::push_small("k-small", "More", cx).test_support())
            .child(kit::switch("k-switch", true, cx).test_support())
            .child(kit::checkbox("k-check", true, cx).test_support())
            .child(kit::alert_button("k-alert", "Delete", true, false, cx).test_support())
    }
}

fn open(cx: &mut TestAppContext) -> (WindowHandle<Root>, Entity<Page>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
    });
    let mut page = None;
    let window = cx.open_window(size(px(600.), px(700.)), |window, cx| {
        let view = cx.new(|_| Page { clicks: 0 });
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    (window, page.unwrap())
}

fn sized(window: &Window, id: &'static str) -> (f32, f32) {
    let bounds = window.find(id).bounds();
    (f32::from(bounds.size.width), f32::from(bounds.size.height))
}

fn says(window: &Window, id: &'static str) -> String {
    format!("{:?}", window.find(id).label())
}

#[gpui_kit::test]
fn the_controls_of_a_sheet_are_drawn_at_their_sizes_and_say_what_they_are(cx: &mut TestAppContext) {
    let (window, page) = open(cx);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(sized(window, "s-ok").1, 24.);
        assert_eq!(says(window, "s-ok"), format!("{:?}", Some("OK")));
        assert_eq!(sized(window, "s-small").1, 20.);
        assert_eq!(says(window, "s-check"), format!("{:?}", Some("Keep · on")));
        assert_eq!(sized(window, "s-popup").1, 24.);
        assert_eq!(says(window, "s-way-0"), format!("{:?}", Some("One")));
        assert_eq!(says(window, "s-way-1"), format!("{:?}", Some("Two · chosen")));
        assert_eq!(sized(window, "s-answer"), (260., 30.));
        assert_eq!(sized(window, "s-alert").0, 260.);
        assert_eq!(says(window, "s-alert"), format!("{:?}", Some("Remove it? It goes to the trash.")));
        window.click("s-ok", cx);
    })
    .unwrap();
    cx.update(|cx| assert_eq!(page.read(cx).clicks, 1));
}

#[gpui_kit::test]
fn the_controls_of_a_form_are_drawn_at_their_sizes(cx: &mut TestAppContext) {
    let (window, page) = open(cx);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(sized(window, "f-ok").1, 24.);
        assert_eq!(sized(window, "f-switch"), (44., 20.));
        assert_eq!(says(window, "f-switch"), format!("{:?}", Some("Sync")));
        assert_eq!(sized(window, "f-check"), (16., 16.));
        assert_eq!(says(window, "f-link"), format!("{:?}", Some("Open")));
        window.click("f-ok", cx);
    })
    .unwrap();
    cx.update(|cx| assert_eq!(page.read(cx).clicks, 10));
}

#[gpui_kit::test]
fn the_controls_under_fixers_names_are_drawn_at_macos_26s_sizes(cx: &mut TestAppContext) {
    let (window, page) = open(cx);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(sized(window, "k-ok").1, 24.);
        assert_eq!(sized(window, "k-small").1, 20.);
        assert_eq!(sized(window, "k-switch"), (44., 20.));
        assert_eq!(sized(window, "k-check"), (16., 16.));
        assert_eq!(sized(window, "k-alert").1, 30.);
        window.click("k-ok", cx);
    })
    .unwrap();
    cx.update(|cx| assert_eq!(page.read(cx).clicks, 100));
}

/// The controls of a given size and state (since 2026-12-27, for windows laid out by measured places).
struct Placed {
    heard: Vec<String>,
    field: Entity<gpui_kit::component::input::InputState>,
    secret: Entity<gpui_kit::component::input::InputState>,
    text: Entity<gpui_kit::component::input::TextareaState>,
}

impl Render for Placed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use sheet::{Arrows, Face, Typing};
        let ink = sheet::ink_of(true, window.is_window_active()).clear();
        let words = sheet::words_width("Save", sheet::BODY, window);
        let width = f32::from(sheet::push_size(None, Some(words), false).width);
        let small = f32::from(sheet::push_size(Some("trash"), None, true).width);
        let (track, parts) = sheet::segments("p-seg", &["One".into(), "Two".into()], &[60., 100.], Some(0), true, true, &ink);
        let (frame, up, down) = sheet::stepper_of("p-up", "p-down", (true, false), &ink);
        let page = cx.entity();
        let bar = sheet::scroll_bar("p-bar", 100., 400., 0., &ink, move |to, _, cx| page.update(cx, |page, _| page.heard.push(format!("scroll {to}"))), window, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(sheet::push_button("p-push", None, Some("Save".into()), None, width, false, Face::Default, true, &ink).test_support().on_click(cx.listener(|page, _, _, _| page.heard.push("push".into()))))
            .child(sheet::push_button("p-cut", Some("trash"), Some("Move to Trash".into()), None, 60., false, Face::Tint(gpui_kit::red()), true, &ink).test_support())
            .child(sheet::push_button("p-symbol", Some("trash"), None, Some("Delete".into()), small, true, Face::On, true, &ink).test_support())
            .child(sheet::menu_button("p-menu", "Newest First", Arrows::UpDown, 120., false, true, &ink).test_support())
            .child(sheet::menu_button("p-menu-small", "Newest First", Arrows::Down, 90., true, false, &ink).test_support())
            .child(sheet::switch_of("p-switch", true, Some(gpui_kit::red()), true, "Sync", &ink).test_support())
            .child(sheet::check("p-check", false, true, "Keep", &ink).test_support())
            .child(track.children(parts.into_iter().map(|part| part.test_support())))
            .child(frame.child(up.test_support()).child(down.test_support()))
            .child(sheet::progress(0.5, 90., &ink).test_support())
            .child(sheet::turning("p-turning", &ink, window, cx).test_support())
            .child(sheet::group_shell(&ink).id("p-group").test_support().w(px(200.)).h(px(40.)).child(sheet::group_rule(&ink)))
            .children(bar.map(|bar| bar.test_support()))
            .child(div().w(px(200.)).h(px(24.)).child(sheet::typing(&self.field, Typing::default(), &ink, cx)))
            .child(div().w(px(200.)).h(px(24.)).child(sheet::typing(&self.secret, Typing { secret: true, ..Typing::default() }, &ink, cx)))
            .child(div().w(px(200.)).h(px(40.)).child(sheet::typing(&self.text, Typing::default(), &ink, cx)))
    }
}

#[gpui_kit::test]
fn the_controls_of_a_given_size_are_drawn_at_it_and_are_heard(cx: &mut TestAppContext) {
    use gpui_kit::component::input::{InputState, TextareaState};
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
    });
    let mut page = None;
    let window = cx.open_window(size(px(600.), px(700.)), |window, cx| {
        let field = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
        let secret = cx.new(|cx| InputState::new(window, cx).masked(true).default_value("hidden"));
        let text = cx.new(|cx| TextareaState::new(window, cx).default_value("one\ntwo\nthree\nfour\nfive"));
        let view = cx.new(|_| Placed { heard: Vec::new(), field, secret, text });
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    let page = page.unwrap();
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        let words = sheet::words_width("Save", sheet::BODY, window);
        assert!(words > 20. && words < 40., "{words}");
        assert_eq!(sized(window, "p-push"), (words + 24., 24.));
        assert_eq!(says(window, "p-push"), format!("{:?}", Some("Save")));
        assert_eq!(sized(window, "p-cut"), (60., 24.));
        assert_eq!(sized(window, "p-symbol").1, 20.);
        assert_eq!(says(window, "p-symbol"), format!("{:?}", Some("Delete")));
        assert_eq!(sized(window, "p-menu"), (120., 24.));
        assert_eq!(sized(window, "p-menu-small"), (90., 20.));
        // The sizes a caller lays out by are those that are drawn.
        assert_eq!(sized(window, "p-push").1, sheet::HEIGHT);
        assert_eq!(sized(window, "p-symbol").1, sheet::SMALL_HEIGHT);
        assert_eq!(sized(window, "p-switch"), sheet::SWITCH);
        assert_eq!(sized(window, "p-check"), (sheet::TICK, sheet::TICK));
        assert_eq!(sized(window, "p-up").0, sheet::STEPPER.0);
        assert_eq!(sized(window, "p-up").1 + sized(window, "p-down").1, sheet::STEPPER.1);
        assert_eq!(sized(window, "p-turning").0, sheet::SPINNER);
        assert_eq!(sized(window, "p-bar").0, sheet::SCROLL_BAR);
        assert_eq!(sized(window, "p-up"), (15., 11.));
        assert_eq!(sized(window, "progress"), (90., 8.));
        assert_eq!(sized(window, "p-turning"), (16., 16.));
        assert_eq!(sized(window, "p-group"), (200., 40.));
        assert_eq!(sized(window, "p-bar"), (15., 100.));
        window.click("p-push", cx);
        // The middle of the bar is under its thumb: a page on.
        window.click("p-bar", cx);
    })
    .unwrap();
    cx.update(|cx| assert_eq!(page.read(cx).heard, ["push", "scroll 90"]));
}

#[test]
fn a_thumb_stands_where_the_content_is_and_the_content_goes_where_the_thumb_is_put() {
    assert_eq!(sheet::thumb(100., 100., 0.), None);
    let (top, long) = sheet::thumb(100., 400., 0.).unwrap();
    assert_eq!((top, long), (3., 24.));
    let (end, _) = sheet::thumb(100., 400., 300.).unwrap();
    assert_eq!(end, 100. - 3. - 24.);
    assert_eq!(sheet::thumb_offset(100., 400., top), 0.);
    assert_eq!(sheet::thumb_offset(100., 400., end), 300.);
}

#[test]
fn clear_colours_give_the_pages_own_over_the_page() {
    for dark in [false, true] {
        let (ink, clear) = (sheet::ink_of(dark, true), sheet::ink_of(dark, true).clear());
        let page = ink.window.to_rgb();
        for (own, over) in [(ink.fill, clear.fill), (ink.label, clear.label), (ink.secondary, clear.secondary), (ink.tertiary, clear.tertiary), (ink.group, clear.group), (ink.rule, clear.rule)] {
            let (own, over) = (own.to_rgb(), over.to_rgb());
            let mixed = over.r * over.a + page.r * (1. - over.a);
            assert!((mixed - own.r).abs() < 0.012, "dark {dark}: {mixed} for {}", own.r);
        }
    }
}

#[test]
fn a_line_of_text_has_the_systems_height_and_a_long_path_is_cut_in_the_middle() {
    assert_eq!([10., 11., 12., 13., 15.].map(sheet::line), [13., 14., 15., 16., 19.]);
    assert_eq!(form::line(13.), sheet::line(13.));
    assert_eq!(sheet::middle("/Users/someone/Documents/report.pdf", 15), "/Users/…ort.pdf");
    assert_eq!(sheet::middle("short", 15), "short");
}

#[gpui_kit::test]
fn the_controls_added_for_the_screens_are_drawn_at_their_sizes(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(sized(window, "n-with").1, 24.);
        assert_eq!(says(window, "n-with"), format!("{:?}", Some("Send")));
        assert_eq!(sized(window, "n-with-small").1, 20.);
        assert_eq!(sized(window, "n-symbol"), (37., 24.));
        assert_eq!(sized(window, "n-radio"), (16., 16.));
        assert_eq!(sized(window, "n-up"), (15., 11.));
        assert_eq!(sized(window, "n-down"), (15., 11.));
        assert_eq!(sized(window, "n-part").1, 20.);
        assert_eq!(sized(window, "n-toggle"), (22., 22.));
        assert_eq!(sized(window, "n-fold"), (16., 22.));
        assert_eq!(sized(window, "n-search"), (200., 26.));
    })
    .unwrap();
}

/// The controls that came from untype studio 2 (2026-12-29).
struct Added {
    heard: Vec<String>,
}

impl Render for Added {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = sheet::ink_of(false, true).clear();
        let page = cx.entity();
        let slider = sheet::slider("a-slider", 0.25, 21, true, "Strength", &ink, move |to, _, cx| page.update(cx, |page, _| page.heard.push(format!("slider {to:.2}"))), window, cx);
        let page = cx.entity();
        let unable = sheet::slider("a-unable", 0.5, 0, false, "Delay", &ink, move |_, _, cx| page.update(cx, |page, _| page.heard.push("unable".into())), window, cx);
        let (track, parts) = sheet::symbol_segments("a-tabs", &[("scissors", "Cut".into()), ("info.circle", "Info".into())], Some(1), true, &ink);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(div().w(px(220.)).child(slider.test_support()))
            .child(div().w(px(220.)).child(unable.test_support()))
            .child(sheet::mini_switch("a-mini", true, true, "Sync", &ink).test_support())
            .child(track.id("a-track").test_support().children(parts))
            .child(div().w(px(120.)).flex().child(sheet::progress_across(0.5, &ink).id("a-bar").test_support()))
            .child(div().w(px(120.)).child(sheet::progress_sweep("a-sweep", &ink).test_support()))
            .child(sheet::progress_ring(0.6, 16., &ink).id("a-ring").test_support())
            .child(sheet::turning_of("a-turning", 32., &ink, window, cx).test_support())
            .child(sheet::row_popup("a-row", "OpenAI", true, &ink).test_support())
            .child(div().w(px(200.)).child(sheet::capsule_search_frame(false, &ink).id("a-search").test_support()))
    }
}

#[gpui_kit::test]
fn the_controls_added_for_untype_studio_are_drawn_at_their_sizes_and_are_heard(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
    });
    let mut page = None;
    let window = cx.open_window(size(px(600.), px(700.)), |window, cx| {
        let view = cx.new(|_| Added { heard: Vec::new() });
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    let page = page.unwrap();
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(sized(window, "a-slider"), (220., sheet::SLIDER));
        assert_eq!(sized(window, "a-mini"), sheet::MINI_SWITCH);
        assert_eq!(says(window, "a-mini"), format!("{:?}", Some("Sync")));
        assert_eq!(sized(window, "a-track"), (2. * sheet::SYMBOL_SEGMENT, 24.));
        assert_eq!(sized(window, "a-bar"), (120., 8.));
        assert_eq!(sized(window, "a-sweep"), (120., 8.));
        assert_eq!(sized(window, "a-ring"), (16., 16.));
        assert_eq!(sized(window, "a-turning"), (32., 32.));
        assert_eq!(sized(window, "a-row").1, 21.5);
        assert_eq!(sized(window, "a-search"), (200., 28.));
        // The middle of the track is the middle of the range; a slider that is not able hears nothing.
        window.click("a-slider", cx);
        window.click("a-unable", cx);
    })
    .unwrap();
    cx.update(|cx| assert_eq!(page.read(cx).heard, ["slider 0.50"]));
}

#[test]
fn a_sliders_ends_are_half_a_knob_inside_the_track() {
    assert_eq!(sheet::slider_fraction(0., 220.), 0.);
    assert_eq!(sheet::slider_fraction(10., 220.), 0.);
    assert_eq!(sheet::slider_fraction(110., 220.), 0.5);
    assert_eq!(sheet::slider_fraction(210., 220.), 1.);
    assert_eq!(sheet::slider_fraction(400., 220.), 1.);
}
