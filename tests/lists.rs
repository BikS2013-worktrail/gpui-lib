//! The long list, the popover and the borderless controls in a window; the sidebar's list: which rows are selected after a click, with the command and shift keys, and with the arrows.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::Root;
use gpui_kit::{AppContext as _, Bounds, Context, InteractiveElement as _, Entity, IntoElement, Modifiers, MouseButton, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px, size};
use gpui_lib::borderless::borderless;
use gpui_lib::long_list::{LazyListState, ScrollAnchor, lazy_list};
use gpui_lib::{controls, looks, source_list::{ListState, SidebarList}};

struct Page {
    list: Entity<ListState<u32>>,
    heard: Rc<RefCell<Vec<String>>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ink = controls::ink_of(false, true);
        let (deleted, menu) = (self.heard.clone(), self.heard.clone());
        let mut list = SidebarList::new("list", &self.list, &ink).header("One");
        for key in 0..5u32 {
            list = list.row(key, |_, _, _| div().h(px(20.)).child("row"));
        }
        div().w(px(200.)).h(px(400.)).child(
            list.on_delete(move |_, _, _| deleted.borrow_mut().push("delete".into())).context_menu(move |key, _, _, _| menu.borrow_mut().push(format!("menu {key}"))),
        )
    }
}

#[gpui_kit::test]
fn the_rows_are_selected_as_in_a_source_list(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
    });
    let heard = Rc::new(RefCell::new(Vec::new()));
    let (list, seen) = (cx.new(ListState::new), heard.clone());
    let for_page = list.clone();
    let window = cx.open_window(size(px(400.), px(500.)), move |window, cx| {
        let page = cx.new(|_| Page { list: for_page, heard: seen });
        Root::new(page, window, cx)
    });
    let cx = &mut VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    // The header is 19.5 high (3 + 14 + 2.5), a row 28.
    let row = |index: usize| point(px(100.), px(19.5 + 28. * index as f32 + 14.));
    let now = |cx: &mut VisualTestContext| list.read_with(cx, |list, _| list.selection().to_vec());
    cx.simulate_click(row(1), Modifiers::default());
    assert_eq!(now(cx), [1]);
    cx.simulate_click(row(3), Modifiers::shift());
    assert_eq!(now(cx), [1, 2, 3]);
    cx.simulate_click(row(2), Modifiers::command());
    assert_eq!(now(cx), [1, 3]);
    // Row 2 was just taken out: the arrow goes on from the last row that is selected.
    cx.simulate_keystrokes("down");
    assert_eq!(now(cx), [4]);
    cx.simulate_keystrokes("up");
    assert_eq!(now(cx), [3]);
    cx.simulate_keystrokes("shift-down");
    assert_eq!(now(cx), [3, 4]);
    cx.simulate_keystrokes("cmd-a");
    assert_eq!(now(cx), [0, 1, 2, 3, 4]);
    cx.simulate_keystrokes("backspace");
    // The right button on a row outside the selection selects it first.
    cx.simulate_click(row(0), Modifiers::default());
    cx.simulate_mouse_down(row(2), MouseButton::Right, Modifiers::default());
    assert_eq!(now(cx), [2]);
    assert_eq!(*heard.borrow(), ["delete", "menu 2"]);
}

struct Pieces {
    lines: LazyListState,
    heard: Rc<RefCell<Vec<String>>>,
}

impl Render for Pieces {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ink = controls::ink_of(false, true);
        let (pressed, out) = (self.heard.clone(), self.heard.clone());
        let off = self.heard.clone();
        let card = controls::popover_card("card", &ink).w(px(100.)).h(px(50.)).on_mouse_down_out(move |_, _, _| out.borrow_mut().push("outside".into()));
        div()
            .size_full()
            .child(div().h(px(20.)).child(borderless("press", |_, _, _| div().size(px(20.))).on_click(move |_, _, _| pressed.borrow_mut().push("press".into()))))
            .child(div().h(px(20.)).child(borderless("off", |_, _, _| div().size(px(20.))).disabled(true).on_click(move |_, _, _| off.borrow_mut().push("off".into()))))
            .child(lazy_list(&self.lines, |index, _, _| div().w_full().h(px(20. + (index % 3) as f32 * 10.)).into_any_element()).w(px(200.)).h(px(200.)))
            .child(controls::popover_over(Bounds::new(point(px(300.), px(100.)), size(px(20.), px(20.))), false, card, &ink))
    }
}

#[gpui_kit::test]
fn a_far_row_is_reached_and_a_press_outside_a_popover_is_heard(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        looks::init(cx);
    });
    let heard = Rc::new(RefCell::new(Vec::new()));
    let lines = LazyListState::new(5000, px(30.));
    let (seen, kept) = (heard.clone(), lines.clone());
    let window = cx.open_window(size(px(500.), px(500.)), move |window, cx| {
        let page = cx.new(|_| Pieces { lines: kept, heard: seen });
        Root::new(page, window, cx)
    });
    let cx = &mut VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    assert!(lines.is_item_visible(0) && !lines.is_item_visible(2500));
    cx.update(|window, cx| lines.scroll_to_item(2500, ScrollAnchor::Top, None, window, cx));
    cx.run_until_parked();
    assert_eq!(lines.first_visible_item(), 2500);
    // On the card (under the middle of its control, 12 points away): not outside.
    cx.simulate_click(point(px(310.), px(150.)), Modifiers::default());
    assert!(heard.borrow().is_empty());
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    cx.simulate_click(point(px(10.), px(30.)), Modifiers::default());
    assert_eq!(*heard.borrow(), ["outside", "press", "outside"]);
}
