//! The three families of controls in a table, a kind of control in each line, for comparing them in a picture:
//! `cargo run --example compare -- <controls|cards> <light|dark>`. The columns: `sheet` as it is drawn in the key
//! window and in a window that is not, `form`, `kit`. Each stands on the ground it is drawn on in its application.
//! `docs/design/controls-comparison.html` is made from pictures of this window.

use gpui_kit::base::Root;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Theme, ThemeMode, h_flex, v_flex};
use gpui_kit::*;
use gpui_lib::{form, icons, kit, looks, sheet};

const LABEL: f32 = 150.;
const CELL: f32 = 216.;
const CARD: f32 = 300.;

struct Compare {
    cards: bool,
    fields: [Entity<InputState>; 4],
}

/// A line of the table: what it shows, then a cell for each column (None: the family has no such control).
fn line(words: &'static str, height: f32, width: f32, grounds: &[Hsla], ink: Hsla, faint: Hsla, cells: Vec<Option<AnyElement>>) -> Div {
    h_flex().h(px(height)).child(div().w(px(LABEL)).flex_none().px(px(12.)).text_size(px(11.)).text_color(faint).child(words)).children(cells.into_iter().enumerate().map(move |(at, cell)| {
        h_flex().w(px(width)).h_full().flex_none().px(px(14.)).gap(px(8.)).bg(grounds[at]).text_color(ink).child(match cell {
            Some(cell) => cell,
            None => div().text_size(px(11.)).text_color(faint).child("none").into_any_element(),
        })
    }))
}

impl Render for Compare {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Drawn again every frame: a symbol's picture is ready a little after the first frame, and a window that is
        // not the key one is not told to draw again by itself.
        window.request_animation_frame();
        let (key, other, look) = (sheet::ink_when(true, cx), sheet::ink_when(false, cx), form::look(cx));
        let ground = looks::system::window(cx);
        let faint = key.secondary;
        let some = |element: AnyElement| Some(element);
        if self.cards {
            let grounds = [ground, ground, ground];
            let answers = |ink: &sheet::Ink, id: &'static str| vec![sheet::answer((id, 0usize), "Remove", sheet::Answer::Destructive, ink).into_any_element(), sheet::answer((id, 1usize), "Cancel", sheet::Answer::Plain, ink).into_any_element()];
            let sides = |ink: &sheet::Ink, id: &'static str| vec![sheet::answer((id, 0usize), "Cancel", sheet::Answer::Plain, ink).into_any_element(), sheet::answer((id, 1usize), "Rename", sheet::Answer::Default, ink).into_any_element()];
            return v_flex()
                .size_full()
                .bg(ground)
                .child(line("", 30., CARD, &grounds, key.label, faint, ["SHEET, key window", "SHEET, window not key", "KIT"].map(|words| some(div().text_size(px(11.)).text_color(faint).child(words).into_any_element())).into()))
                .child(line(
                    "An alert, its buttons one under the other",
                    230.,
                    CARD,
                    &grounds,
                    key.label,
                    faint,
                    vec![
                        some(sheet::alert_card("a-key", "Remove the Document?", Some("It is moved to the trash.".into()), Vec::new(), answers(&key, "a-key-b"), &key).into_any_element()),
                        some(sheet::alert_card("a-other", "Remove the Document?", Some("It is moved to the trash.".into()), Vec::new(), answers(&other, "a-other-b"), &other).into_any_element()),
                        some(kit::alert_card("Remove the Document?", Some("It is moved to the trash.".into()), vec![kit::alert_button("k-a-0", "Remove", true, false, cx).into_any_element(), kit::alert_button("k-a-1", "Cancel", false, false, cx).into_any_element()], cx).into_any_element()),
                    ],
                ))
                .child(line(
                    "An alert with two buttons, side by side",
                    190.,
                    CARD,
                    &grounds,
                    key.label,
                    faint,
                    vec![
                        some(sheet::alert_card_side("s-key", "Rename the Conversation?", Some("It keeps its messages.".into()), Vec::new(), sides(&key, "s-key-b"), &key).into_any_element()),
                        some(sheet::alert_card_side("s-other", "Rename the Conversation?", Some("It keeps its messages.".into()), Vec::new(), sides(&other, "s-other-b"), &other).into_any_element()),
                        some(kit::confirm_card("Rename the Conversation?", Some("It keeps its messages.".into()), kit::pill_button("k-c-0", "Cancel", false, cx).into_any_element(), kit::pill_primary("k-c-1", "Rename", cx).into_any_element(), cx).into_any_element()),
                    ],
                ))
                .child(line(
                    "A destructive question",
                    190.,
                    CARD,
                    &grounds,
                    key.label,
                    faint,
                    vec![
                        None,
                        None,
                        some(kit::confirm_card("Delete the Conversation?", Some("This cannot be undone.".into()), kit::pill_button("k-d-0", "Cancel", false, cx).into_any_element(), kit::pill_button("k-d-1", "Delete", true, cx).into_any_element(), cx).into_any_element()),
                    ],
                ))
                .child(line(
                    "A sheet's card with its line of buttons",
                    170.,
                    CARD,
                    &grounds,
                    key.label,
                    faint,
                    vec![
                        some(sheet::card(260., &key).child(sheet::title("New Folder")).child(sheet::callout("A sentence about it.", &key)).child(sheet::actions(false, vec![sheet::button("c-key-0", "Cancel", sheet::Push::Plain, true, &key).into_any_element(), sheet::button("c-key-1", "Create", sheet::Push::Default, true, &key).into_any_element()])).into_any_element()),
                        some(sheet::card(260., &other).child(sheet::title("New Folder")).child(sheet::callout("A sentence about it.", &other)).child(sheet::actions(false, vec![sheet::button("c-other-0", "Cancel", sheet::Push::Plain, true, &other).into_any_element(), sheet::button("c-other-1", "Create", sheet::Push::Default, true, &other).into_any_element()])).into_any_element()),
                        some(kit::sheet_card(260., cx).p(px(16.)).flex().flex_col().gap(px(12.)).child(div().font_weight(FontWeight::BOLD).child("New Folder")).child(div().text_color(looks::system::secondary(cx)).child("A sentence about it.")).child(h_flex().justify_end().gap(px(8.)).child(kit::push_text("k-s-0", "Cancel", cx)).child(kit::prominent("k-s-1", "Create", kit::accent(cx), true, cx))).into_any_element()),
                    ],
                ));
        }
        let grounds = [key.card, other.card, look.window, ground];
        let of_sheet = |ink: &sheet::Ink, id: &'static str, what: usize, window: &Window, cx: &App, field: &Entity<InputState>| -> Option<AnyElement> {
            let id = (id, what);
            match what {
                0 => Some(sheet::button(id, "Cancel", sheet::Push::Plain, true, ink).into_any_element()),
                1 => Some(sheet::button(id, "Save", sheet::Push::Default, true, ink).into_any_element()),
                2 => Some(sheet::button(id, "Save", sheet::Push::Plain, false, ink).into_any_element()),
                3 => Some(sheet::small_button(id, "Choose…", true, ink).into_any_element()),
                5 => Some(h_flex().gap(px(14.)).child(sheet::checkbox((id.0, 50usize), true, "On", true, ink)).child(sheet::checkbox((id.0, 51usize), false, "Off", true, ink)).into_any_element()),
                7 => Some(sheet::popup(id, None, "Newest First", ink).into_any_element()),
                8 => {
                    let (bar, parts) = sheet::segmented(id.0, &["One", "Two", "Three"], 0, ink);
                    Some(bar.children(parts).into_any_element())
                }
                9 => Some(sheet::field(field, id, window, cx, ink).into_any_element()),
                _ => None,
            }
        };
        let of_form = |what: usize, window: &Window, cx: &App, field: &Entity<InputState>| -> Option<AnyElement> {
            let id = ("f", what);
            match what {
                0 => Some(form::button(id, "Cancel", true, &look).into_any_element()),
                1 => Some(form::default_button(id, "Save", true, &look).into_any_element()),
                2 => Some(form::button(id, "Save", false, &look).into_any_element()),
                4 => Some(form::danger_button(id, "Delete", &look).into_any_element()),
                5 => Some(h_flex().gap(px(14.)).child(form::checkbox(("f", 50usize), true, "On", &look)).child(form::checkbox(("f", 51usize), false, "Off", &look)).into_any_element()),
                6 => Some(h_flex().gap(px(14.)).child(form::switch(("f", 60usize), true, "On", &look)).child(form::switch(("f", 61usize), false, "Off", &look)).into_any_element()),
                9 => Some(form::field(field, id, window, cx, &look).into_any_element()),
                10 => Some(v_flex().w_full().child(form::header("A Section", &look)).child(form::group(vec![h_flex().h(px(36.)).child(form::text(form::BODY).child("First row")).into_any_element(), h_flex().h(px(36.)).child(form::text(form::BODY).child("Second row")).into_any_element()], &look)).into_any_element()),
                _ => None,
            }
        };
        let of_kit = |what: usize, cx: &App, field: &Entity<InputState>| -> Option<AnyElement> {
            let id = ("k", what);
            match what {
                0 => Some(kit::push_text(id, "Cancel", cx).into_any_element()),
                1 => Some(kit::prominent(id, "Save", kit::accent(cx), true, cx).into_any_element()),
                2 => Some(kit::prominent(id, "Save", kit::accent(cx), false, cx).into_any_element()),
                3 => Some(kit::push_small(id, "Choose…", cx).into_any_element()),
                5 => Some(h_flex().gap(px(14.)).child(kit::checkbox(("k", 50usize), true, cx)).child(kit::checkbox(("k", 51usize), false, cx)).into_any_element()),
                6 => Some(h_flex().gap(px(14.)).child(kit::switch(("k", 60usize), true, cx)).child(kit::switch(("k", 61usize), false, cx)).into_any_element()),
                7 => Some(h_flex().gap(px(8.)).child(kit::popup(id, "Newest First", cx)).child(kit::pulldown(("k", 70usize), "Menu", true, cx)).into_any_element()),
                8 => Some(kit::segmented(180., (0..3).map(|at| kit::segment(("k-seg", at), ["One", "Two", "Three"][at], at == 0, cx)).collect(), cx).into_any_element()),
                9 => Some(kit::field(field, cx).flex_1().into_any_element()),
                10 => Some(v_flex().w_full().gap(px(8.)).child(kit::heading("A Section", cx)).child(kit::group(vec![kit::row("First row", div()).into_any_element(), kit::row("Second row", div()).into_any_element()], cx)).into_any_element()),
                _ => None,
            }
        };
        let kinds: [(&'static str, f32); 11] = [("Push button", 44.), ("Default button", 44.), ("Button that is off", 44.), ("Small button", 44.), ("Destructive button", 44.), ("Check box, on and off", 44.), ("Switch, on and off", 44.), ("Pop-up button", 44.), ("Segmented control", 44.), ("Text field", 44.), ("Section of a form", 130.)];
        let mut table = v_flex().size_full().bg(ground).child(line("", 30., CELL, &[ground; 4], key.label, faint, ["SHEET, key window", "SHEET, window not key", "FORM", "KIT"].map(|words| some(div().text_size(px(11.)).text_color(faint).child(words).into_any_element())).into()));
        for (what, (words, height)) in kinds.into_iter().enumerate() {
            let cells = vec![of_sheet(&key, "s", what, window, cx, &self.fields[0]), of_sheet(&other, "o", what, window, cx, &self.fields[1]), of_form(what, window, cx, &self.fields[2]), of_kit(what, cx, &self.fields[3])];
            table = table.child(line(words, height, CELL, &grounds, key.label, faint, cells));
        }
        table
    }
}

fn main() {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let (cards, dark) = match said.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [page @ ("controls" | "cards"), appearance @ ("light" | "dark")] => (page == "cards", appearance == "dark"),
        _ => {
            eprintln!("compare: say the page and the appearance: compare <controls|cards> <light|dark>");
            std::process::exit(2);
        }
    };
    gpui_kit::application().with_assets(icons::AppAssets).run(move |cx| {
        gpui_kit::init(cx);
        Theme::change(if dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
        looks::init(cx);
        let extent = if cards { size(px(LABEL + 3. * CARD), px(30. + 230. + 190. + 190. + 170.)) } else { size(px(LABEL + 4. * CELL), px(30. + 10. * 44. + 130.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, extent, cx))), titlebar: None, ..Default::default() };
        gpui_kit::open_window(options, cx, move |window, cx| {
            let fields = ["Name", "Name", "Name", "Name"].map(|words| cx.new(|cx| InputState::new(window, cx).placeholder(words)));
            let view = cx.new(|_| Compare { cards, fields });
            cx.new(|cx| Root::new(view, window, cx))
        })
        .detach_and_log_err(cx);
        // In front, so that the system draws its frames: a covered window gets none, and the symbols never appear.
        cx.activate(true);
    });
}
