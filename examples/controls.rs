//! A window with the three families of controls side by side, for looking at them: `cargo run --example controls`.
//! Left: a sheet's controls and an alert as macOS 26 draws them (`sheet`). Middle: a grouped form's (`form`).
//! Right: the controls and the alert as AppKit drew them before macOS 26 (`kit`). Last: the controls of a given size and
//! state, in the clear colours (`controls`), and those that came from untype studio 2: slider, progress, list.

use gpui_kit::base::Root;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_lib::borderless::{BorderlessPicker, borderless};
use gpui_lib::long_list::{LazyListState, lazy_list};
use gpui_lib::source_list::{ListState, SidebarList};
use gpui_lib::{controls, form, icons, kept, kit, looks, sheet};

struct Controls {
    on: bool,
    chosen: usize,
    fields: [Entity<InputState>; 3],
    typed: Entity<InputState>,
    secret: Entity<InputState>,
    lines: Entity<TextareaState>,
    /// Objects the window keeps (`kept`), with their own tool tip, menu and focus.
    kept: (kept::SwitchControl, kept::PopUpControl, kept::LabelledButton, kept::TextField),
    /// Text to select, and a popover with the button it stands under.
    #[cfg(target_os = "macos")]
    native: (kept::NativeText, std::rc::Rc<std::cell::RefCell<Option<kept::Popover>>>),
    /// Where the scroll bar of the fourth column was put.
    at: f32,
    /// The last column: the slider's place, and the sidebar's list.
    slid: f64,
    list: Entity<ListState<u32>>,
    long: LazyListState,
    /// The drawn popover is open; where its button is.
    open: bool,
    place: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
}

impl Render for Controls {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (ink, look) = (sheet::ink(window, cx), form::look(cx));
        let on = self.on;
        let flip = || cx.listener(|this: &mut Self, _: &ClickEvent, _, cx| {
            this.on = !this.on;
            cx.notify();
        });
        let heading = |words: &'static str| sheet::caption(words, ink.secondary);
        let (bar, parts) = sheet::segmented("s-way", &["One", "Two", "Three"], self.chosen, &ink);
        let parts = parts.into_iter().enumerate().map(|(at, part)| {
            part.on_click(cx.listener(move |this, _, _, cx| {
                this.chosen = at;
                cx.notify();
            }))
        });
        let of_sheet = v_flex()
            .w(px(300.))
            .gap(px(12.))
            .child(heading("SHEET (macOS 26)"))
            .child(h_flex().gap(px(8.)).child(sheet::button("s-cancel", "Cancel", sheet::Push::Plain, true, &ink)).child(sheet::button("s-ok", "Save", sheet::Push::Default, true, &ink)).child(sheet::button("s-off", "Off", sheet::Push::Plain, false, &ink)).child(sheet::small_button("s-small", "Small", true, &ink)))
            .child(h_flex().gap(px(12.)).child(sheet::checkbox("s-check", on, "A check box", true, &ink).on_click(flip())).child(sheet::popup("s-popup", None, "Newest First", &ink)))
            .child(h_flex().child(bar.children(parts)))
            .child(h_flex().child(sheet::field(&self.fields[0], "s-field", window, cx, &ink)))
            .child(sheet::callout("A sentence under a field, in the secondary colour.", &ink))
            .child(sheet::alert_card("s-alert", "Remove the Document?", Some("It is moved to the trash.".into()), Vec::new(), vec![sheet::answer("s-remove", "Remove", sheet::Answer::Destructive, &ink).into_any_element(), sheet::answer("s-keep", "Cancel", sheet::Answer::Plain, &ink).into_any_element()], &ink));
        let of_form = v_flex()
            .w(px(300.))
            .gap(px(12.))
            .child(heading("FORM (macOS 26)"))
            .child(h_flex().gap(px(8.)).child(form::button("f-plain", "Choose…", true, &look)).child(form::default_button("f-ok", "Save", true, &look)).child(form::danger_button("f-danger", "Delete", &look)).child(form::button("f-off", "Off", false, &look)))
            .child(form::header("A Section", &look))
            .child(form::group(
                vec![
                    h_flex().h(px(36.)).justify_between().child(form::text(form::BODY).child("A switch")).child(form::switch("f-switch", on, "A switch", &look).on_click(flip())).into_any_element(),
                    h_flex().h(px(36.)).justify_between().child(form::text(form::BODY).child("A check box")).child(form::checkbox("f-check", on, "A check box", &look).on_click(flip())).into_any_element(),
                    h_flex().h(px(36.)).gap(px(8.)).child(form::text(form::BODY).child("A field")).child(form::field(&self.fields[1], "f-field", window, cx, &look)).into_any_element(),
                ],
                &look,
            ))
            .child(h_flex().gap(px(10.)).child(form::link("f-link", "A link", form::CALLOUT, &look)).child(form::icon_button("f-icon", "info.circle", "The application's hint", true, &look)))
            .child(form::label("checkmark.circle", "A label with its symbol", form::CALLOUT, look.green));
        let of_kit = v_flex()
            .w(px(300.))
            .gap(px(12.))
            .child(heading("KIT (before macOS 26)"))
            .child(h_flex().gap(px(8.)).child(kit::push_text("k-plain", "Cancel", cx)).child(kit::prominent("k-ok", "Save", kit::accent(cx), true, cx)).child(kit::prominent("k-off", "Off", kit::accent(cx), false, cx)).child(kit::push_small("k-small", "Small", cx)))
            .child(h_flex().gap(px(12.)).child(kit::switch("k-switch", on, cx).on_click(flip())).child(kit::checkbox("k-check", on, cx).on_click(flip())).child(kit::popup("k-popup", "Newest First", cx)).child(kit::pulldown("k-pull", "Menu", true, cx)))
            .child(kit::segmented(200., (0..3).map(|at| kit::segment(("k-seg", at), ["One", "Two", "Three"][at], at == self.chosen, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.chosen = at;
                cx.notify();
            }))).collect(), cx))
            .child(kit::heading("A Section", cx))
            .child(kit::group(vec![kit::row("A switch", kit::switch("k-row-switch", on, cx)).into_any_element(), kit::row("A field", kit::field(&self.fields[2], cx).w(px(140.))).into_any_element()], cx))
            .child(h_flex().gap(px(6.)).child(kit::capsule("Category", kit::color::orange().opacity(0.25))).child(kit::spinner()))
            .child(kit::alert_card("Delete the Email?", Some("It is moved to Deleted Items.".into()), vec![kit::alert_button("k-delete", "Delete", true, false, cx).into_any_element(), kit::alert_button("k-keep", "Cancel", false, false, cx).into_any_element()], cx));
        let ink = ink.clear();
        let wide = |words: &str, window: &Window| f32::from(controls::push_size(None, Some(controls::words_width(words, controls::BODY, window)), false).width);
        let (save, off) = (wide("Save", window), wide("Off", window));
        let small = f32::from(controls::push_size(Some("trash"), None, true).width);
        let titles = ["One".into(), "Two".into(), "Three".into()];
        let (track, parts) = controls::segments("p-seg", &titles, &[50., 50., 60.], Some(self.chosen), true, true, &ink);
        let parts = parts.into_iter().enumerate().map(|(at, part)| part.on_click(cx.listener(move |this, _, _, cx| {
            this.chosen = at;
            cx.notify();
        }))).collect::<Vec<_>>();
        let (stepper, up, down) = controls::stepper_of("p-up", "p-down", (true, false), &ink);
        let page = cx.entity();
        let bar = controls::scroll_bar("p-bar", 80., 240., self.at, &ink, move |to, _, cx| page.update(cx, |this, cx| {
            this.at = to;
            cx.notify();
        }), window, cx);
        let turning = controls::turning("p-turning", &ink, window, cx);
        let typed = controls::typing(&self.typed, controls::Typing::default(), &ink, cx);
        let secret = controls::typing(&self.secret, controls::Typing { secret: true, ..controls::Typing::default() }, &ink, cx);
        let lines = controls::typing(&self.lines, controls::Typing { room: controls::editor_room(), ..controls::Typing::default() }, &ink, cx);
        let flip = || cx.listener(|this: &mut Self, _: &ClickEvent, _, cx| {
            this.on = !this.on;
            cx.notify();
        });
        let room = || div().w(px(140.)).h(px(controls::HEIGHT));
        let of_size = v_flex()
            .w(px(300.))
            .gap(px(12.))
            .child(heading("OF A GIVEN SIZE (clear colours)"))
            .child(h_flex().gap(px(8.))
                .child(controls::push_button("p-save", None, Some("Save".into()), None, save, false, controls::Face::Default, true, &ink))
                .child(controls::push_button("p-tint", None, Some("Save".into()), None, save, false, controls::Face::Tint(kit::color::orange()), true, &ink))
                .child(controls::push_button("p-off", None, Some("Off".into()), None, off, false, controls::Face::Default, false, &ink))
                .child(controls::push_button("p-trash", Some("trash"), None, Some("Delete".into()), small, true, controls::Face::Plain, true, &ink)))
            .child(h_flex().gap(px(8.))
                .child(controls::menu_button("p-menu", "Newest First", controls::Arrows::UpDown, 140., false, true, &ink))
                .child(controls::menu_button("p-pull", "Menu", controls::Arrows::Down, 80., true, true, &ink)))
            .child(h_flex().gap(px(12.))
                .child(controls::switch_of("p-switch", on, None, true, "A switch", &ink).on_click(flip()))
                .child(controls::switch_of("p-switch-tint", on, Some(kit::color::orange()), true, "A tinted switch", &ink).on_click(flip()))
                .child(controls::switch_of("p-switch-off", on, None, false, "A switch that is off", &ink))
                .child(controls::check("p-check", on, true, "A check box", &ink).on_click(flip())))
            .child(h_flex().gap(px(12.)).child(track.children(parts)).child(stepper.child(up).child(down)))
            .child(h_flex().gap(px(12.)).child(controls::progress(0.6, 96., &ink)).child(turning))
            .child(h_flex().gap(px(8.)).child(room().child(controls::field_frame(false, &ink).size_full().px(px(controls::FIELD_ROOM)).child(typed))).child(room().child(controls::field_frame(false, &ink).size_full().px(px(controls::FIELD_ROOM)).child(secret))))
            .child(div().w(px(288.)).h(px(70.)).child(controls::area_frame(false, &ink).size_full().child(lines)))
            .child(controls::group_shell(&ink).w(px(288.)).child(div().h(px(36.)).p(px(10.)).child("A box")).child(controls::group_rule(&ink)).child(div().h(px(36.)).p(px(10.)).child("of rows")))
            .child(h_flex().h(px(80.)).children(bar));
        self.kept.0.set_tooltip(Some("A kept switch"));
        let kept_row = h_flex()
            .gap(px(8.))
            .child(self.kept.0.element(window, cx))
            .child(self.kept.1.element(window, cx))
            .child(self.kept.2.element(kept::ButtonLabel::label("Kept", "tray"), true, window, cx))
            .child(self.kept.3.element(window, cx));
        let tint = look.label;
        let plain = |id: &'static str, off: bool| {
            kept::PlainButton::new(id, move |state, _, _| div().text_color(tint.opacity(state.dim())).child(if off { "Plain, off" } else { "Plain" }).into_any_element())
                .disabled(off)
                .on_click(|_, _, _| println!("plain"))
        };
        let of_size = of_size.child(kept_row).child(h_flex().gap(px(12.)).child(plain("p-plain", false)).child(plain("p-plain-off", true)).children(self.popover_button()));
        #[cfg(target_os = "macos")]
        let of_size = {
            self.native.0.set_backing(look.window.into(), cx);
            of_size.child(self.native.0.element())
        };
        let page = cx.entity();
        let slider = controls::slider("a-slider", self.slid, 21, true, "Strength", &ink, move |to, _, cx| page.update(cx, |this, cx| {
            // To the nearest of the 21 values.
            this.slid = (to * 20.).round() / 20.;
            cx.notify();
        }), window, cx);
        let unable = controls::slider("a-unable", 0.5, 0, false, "Delay", &ink, |_, _, _| (), window, cx);
        let (tabs, parts) = controls::symbol_segments("a-tabs", &[("text.bubble", "Ask".into()), ("scissors", "Cut".into()), ("info.circle", "Info".into())], Some(self.chosen), true, &ink);
        let parts = parts.into_iter().enumerate().map(|(at, part)| part.on_click(cx.listener(move |this, _, _, cx| {
            this.chosen = at;
            cx.notify();
        }))).collect::<Vec<_>>();
        let (mini, regular) = (controls::turning_of("a-mini-turning", 10., &ink, window, cx), controls::turning_of("a-regular-turning", 32., &ink, window, cx));
        let mut list = SidebarList::new("a-list", &self.list, &ink).header("A sidebar's list");
        for key in 0..4u32 {
            list = list.row(key, move |_, _, _| div().child(format!("Row {}", key + 1)));
        }
        let flip = cx.listener(|this: &mut Self, _: &ClickEvent, _, cx| {
            this.on = !this.on;
            cx.notify();
        });
        let marked = self.place.clone();
        let of_studio = v_flex()
            .w(px(240.))
            .gap(px(12.))
            .child(heading("SLIDER, PROGRESS, LIST"))
            .child(slider)
            .child(unable)
            .child(h_flex().gap(px(12.)).child(controls::mini_switch("a-switch", on, true, "A mini switch", &ink).on_click(flip)).child(tabs.children(parts)))
            .child(h_flex().child(controls::progress_across(self.slid as f32, &ink)))
            .child(controls::progress_sweep("a-sweep", &ink))
            .child(h_flex().gap(px(12.)).child(controls::progress_ring(self.slid as f32, 16., &ink)).child(mini).child(regular))
            .child(h_flex().child(controls::row_popup("a-row", "OpenAI", true, &ink)))
            .child(controls::capsule_search_frame(false, &ink).child(controls::plain_field(&self.fields[2], "a-search")))
            .child(div().h(px(150.)).w_full().child(list))
            .child(lazy_list(&self.long, |index, _, _| div().w_full().py(px(2.)).child(format!("Line {} of 5000", index + 1)).into_any_element()).w_full().h(px(70.)))
            .child(
                h_flex()
                    .gap(px(16.))
                    .child(div().relative().child(canvas(move |bounds, _, _| marked.set(bounds), |_, _, _, _| ()).absolute().size_full()).child(borderless("a-open", |_, _, _| "Drawn popover").on_click(cx.listener(|this, _, _, cx| {
                        this.open = !this.open;
                        cx.notify();
                    }))))
                    .child(BorderlessPicker::new("a-speed", ["1x", "2x"], Some(0))),
            )
            .when(self.open, |column| {
                let card = controls::popover_card("a-card", &ink).p(px(14.)).child("Drawn in the window").on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.open = false;
                    cx.notify();
                }));
                column.child(controls::popover_over(self.place.get(), true, card, &ink))
            });
        kept::with_focus_traversal(h_flex()).size_full().items_start().p(px(24.)).gap(px(24.)).bg(look.window).text_color(look.label).child(of_sheet).child(of_form).child(of_kit).child(of_size).child(of_studio)
    }
}

/// What the popover shows.
#[cfg(target_os = "macos")]
struct InPopover;

#[cfg(target_os = "macos")]
impl Render for InPopover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(14.)).text_color(form::look(cx).label).child("The content of a popover")
    }
}

impl Controls {
    /// A plain button that opens and closes the popover under itself.
    #[cfg(target_os = "macos")]
    fn popover_button(&self) -> Option<Div> {
        let (popover, place) = (self.native.1.clone(), std::rc::Rc::new(std::cell::Cell::new(Bounds::default())));
        let marked = place.clone();
        let button = kept::PlainButton::new("p-popover", |state, _, _| div().text_color(kit::color::orange().opacity(state.dim())).child("Popover").into_any_element()).on_click(move |_, window, _| {
            if let (Some(popover), Some(view)) = (popover.borrow().as_ref(), gpui_lib::appkit::ns_view(window)) {
                if popover.is_shown() { popover.close() } else { popover.show_below(&view, place.get()) }
            }
        });
        Some(div().relative().child(button).child(canvas(move |bounds, _, _| marked.set(bounds), |_, _, _, _| ()).absolute().size_full()))
    }

    #[cfg(not(target_os = "macos"))]
    fn popover_button(&self) -> Option<Div> {
        None
    }
}

fn main() {
    gpui_kit::application().with_assets(icons::AppAssets).run(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
        kept::init(|window| controls::ink_of(matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark), window.is_window_active()).clear(), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1690.), px(760.)), cx))),
            titlebar: Some(TitlebarOptions { title: Some("gpui-lib: controls".into()), ..Default::default() }),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            let fields = ["In a sheet", "In a form", "Before macOS 26"].map(|words| cx.new(|cx| InputState::new(window, cx).placeholder(words)));
            let typed = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
            let secret = cx.new(|cx| InputState::new(window, cx).masked(true).default_value("hidden"));
            let lines = cx.new(|cx| TextareaState::new(window, cx).default_value("one\ntwo\nthree\nfour\nfive\nsix"));
            let font = controls::Typing { size: controls::BODY, line: 16., ..Default::default() };
            let kept = (
                kept::switch(true, window, |on, _, _| println!("switch {on}")),
                kept::pop_up(&["Newest", "Oldest"], Some(0), false, window, |at, _, _| println!("item {at}")),
                kept::labelled_button(false, window, |_, _| println!("pressed")),
                kept::text_field(kept::TextFieldStyle::RoundedBorder, "", Some("Kept"), font, window, cx, |event, _, _| println!("{event:?}")),
            );
            #[cfg(target_os = "macos")]
            let native = {
                let text = kept::native_selectable_text("Text that can be selected and copied, over as many lines as it needs.", &objc2_app_kit::NSFont::systemFontOfSize(13.), form::look(cx).label.into(), 288., window, cx).expect("a label");
                let popover = std::rc::Rc::<std::cell::RefCell<_>>::default();
                let (kept, opened) = (popover.clone(), kept::Popover::new(size(px(220.), px(60.)), 0.55, cx, || println!("popover closed"), |_, cx| cx.new(|_| InPopover)));
                cx.spawn(async move |_| *kept.borrow_mut() = opened.await.ok()).detach();
                (text, popover)
            };
            let list = cx.new(ListState::new);
            let view = cx.new(|_| Controls {
                slid: 0.35, list, long: LazyListState::new(5000, px(20.)), open: false, place: Default::default(),
                #[cfg(target_os = "macos")]
                native,
                kept, on: true, chosen: 0, fields, typed, secret, lines, at: 0. });
            cx.new(|cx| Root::new(view, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
