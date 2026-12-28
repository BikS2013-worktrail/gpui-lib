//! The kept controls in a window without a screen: they know their value, tell a change once and later, say the size
//! they are drawn at, and a field does not lose what it is given.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::Root;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, Window, WindowHandle, div, px, size};
use gpui_lib::controls::{self, Typing};
use gpui_lib::kept::{self, *};

type Told = Rc<RefCell<Vec<String>>>;

struct Page {
    switch: SwitchControl,
    button: LabelledButton,
    parts: SegmentedControl,
    popup: PopUpControl,
    field: TextField,
    /// What the application's model says the field holds.
    model: Rc<RefCell<String>>,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.field.follow(&self.model.borrow().clone(), window, cx);
        with_focus_traversal(div())
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(self.switch.element(window, cx))
            .child(self.button.element(ButtonLabel::text("Save"), true, window, cx))
            .child(self.parts.element(window, cx))
            .child(self.popup.element(window, cx))
            .child(self.field.element(window, cx))
    }
}

fn open(cx: &mut TestAppContext) -> (WindowHandle<Root>, gpui_kit::Entity<Page>, Told, Rc<RefCell<String>>) {
    let (told, model): (Told, Rc<RefCell<String>>) = Default::default();
    cx.update(|cx| {
        gpui_kit::init(cx);
        kept::init(|window| controls::ink_of(false, window.is_window_active()).clear(), cx);
    });
    let (mut page, tells, holds) = (None, told.clone(), model.clone());
    let window = cx.open_window(size(px(400.), px(300.)), |window, cx| {
        let say = |what: &'static str| {
            let told = tells.clone();
            move |value: String| told.borrow_mut().push(format!("{what} {value}"))
        };
        let (on, press, part, item, typed) = (say("switch"), say("button"), say("part"), say("item"), say("field"));
        let font = Typing { size: controls::BODY, line: 16., ..Typing::default() };
        let view = Page {
            switch: switch(false, window, move |now, _, _| on(now.to_string())),
            button: labelled_button(false, window, move |_, _| press(String::new())),
            parts: segmented(&["One", "Two"], Some(0), false, window, move |at, _, _| part(at.to_string())),
            popup: pop_up(&["Newest", "Oldest"], Some(1), false, window, move |at, _, _| item(at.to_string())),
            field: text_field(TextFieldStyle::RoundedBorder, "", None, font, window, cx, move |event, _, _| typed(format!("{event:?}"))),
            model: holds,
        };
        let view = cx.new(|_| view);
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    (window, page.unwrap(), told, model)
}

#[gpui_kit::test]
fn what_the_user_does_is_told_once_and_later(cx: &mut TestAppContext) {
    let (_, page, told, _) = open(cx);
    page.update(cx, |page, cx| {
        page.switch.perform_click(cx);
        page.button.perform_click(cx);
        page.parts.choose(1, cx);
        page.popup.choose(0, cx);
        // Not from inside the call.
        assert!(told.borrow().is_empty());
    });
    cx.run_until_parked();
    let mut all = told.borrow().clone();
    all.sort();
    assert_eq!(all, ["button ", "item 0", "part 1", "switch true"]);
    page.update(cx, |page, _| {
        assert!(page.switch.is_on());
        assert_eq!((page.parts.selected(), page.popup.title().as_ref()), (Some(1), "Newest"));
        // From the model: nothing is told.
        page.switch.set_on(false);
    });
    cx.run_until_parked();
    assert_eq!(told.borrow().len(), 4);
}

#[gpui_kit::test]
fn a_disabled_switch_hears_no_click(cx: &mut TestAppContext) {
    let (_, page, told, _) = open(cx);
    page.update(cx, |page, cx| {
        page.switch.set_enabled(false);
        page.switch.perform_click(cx);
    });
    cx.run_until_parked();
    assert!(told.borrow().is_empty());
}

#[gpui_kit::test]
fn the_sizes_are_those_of_the_library(cx: &mut TestAppContext) {
    let (window, page, _, _) = open(cx);
    window
        .update(cx, |_, window, cx| {
            let page = page.read(cx);
            assert_eq!(page.button.layout_size(&ButtonLabel::text("Save"), window).1, controls::HEIGHT);
            assert_eq!(page.popup.layout_size(window).1, controls::HEIGHT);
            assert_eq!(page.field.layout_size(), (100., controls::HEIGHT));
            // Equal parts.
            let own = controls::segment_width(button_title_width("One", false, window).max(button_title_width("Two", false, window)), false);
            assert_eq!(page.parts.layout_size(window).0, 2. * own);
        })
        .unwrap();
}

#[gpui_kit::test]
fn a_field_follows_its_model_and_its_line_breaks_are_spaces(cx: &mut TestAppContext) {
    let (_, page, _, model) = open(cx);
    *model.borrow_mut() = "two\nlines".into();
    page.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    page.update(cx, |page, cx| assert_eq!(page.field.text(cx), "two lines"));
}

/// What a plain button is drawn as, and how often it was pressed.
struct Plain {
    disabled: bool,
    drawn: Rc<RefCell<Vec<PlainButtonState>>>,
    pressed: Told,
}

impl Render for Plain {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (drawn, pressed) = (self.drawn.clone(), self.pressed.clone());
        div().size_full().child(
            PlainButton::new("plain", move |state, _, _| {
                drawn.borrow_mut().push(state);
                div().w(px(40.)).h(px(20.)).into_any_element()
            })
            .disabled(self.disabled)
            .on_click(move |_, _, _| pressed.borrow_mut().push("plain".into())),
        )
    }
}

#[gpui_kit::test]
fn a_plain_button_looks_pressed_while_it_is_held_and_hears_a_release_inside(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, VisualTestContext, point};
    let (drawn, pressed): (Rc<RefCell<Vec<PlainButtonState>>>, Told) = Default::default();
    cx.update(gpui_kit::init);
    let (mut page, parts) = (None, (drawn.clone(), pressed.clone()));
    let window = cx.open_window(size(px(200.), px(100.)), |window, cx| {
        let view = cx.new(|_| Plain { disabled: false, drawn: parts.0, pressed: parts.1 });
        page = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    let page = page.unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let (inside, outside) = (point(px(10.), px(10.)), point(px(150.), px(80.)));
    let last = || *drawn.borrow().last().unwrap();
    assert_eq!(last(), PlainButtonState::Normal);
    cx.simulate_mouse_down(inside, MouseButton::Left, Modifiers::default());
    assert_eq!(last(), PlainButtonState::Pressed);
    // Out of it with the button held, and back.
    cx.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::default());
    assert_eq!(last(), PlainButtonState::Normal);
    cx.simulate_mouse_move(inside, Some(MouseButton::Left), Modifiers::default());
    assert_eq!(last(), PlainButtonState::Pressed);
    cx.simulate_mouse_up(inside, MouseButton::Left, Modifiers::default());
    assert_eq!((last(), pressed.borrow().len()), (PlainButtonState::Normal, 1));
    // Let go outside: nothing.
    cx.simulate_mouse_down(inside, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::default());
    assert_eq!((last(), pressed.borrow().len()), (PlainButtonState::Normal, 1));
    page.update(&mut cx, |page, cx| {
        page.disabled = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_click(inside, Modifiers::default());
    assert_eq!((last(), pressed.borrow().len()), (PlainButtonState::Disabled, 1));
    assert_eq!([PlainButtonState::Normal, PlainButtonState::Pressed, PlainButtonState::Disabled].map(PlainButtonState::dim), [1., controls::PLAIN_PRESSED, controls::PLAIN_DISABLED]);
}
