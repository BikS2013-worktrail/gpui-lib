//! The controls that hold a value: switch, check box, pop-up and pull-down, segmented, stepper; and
//! the two that show progress.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, Div, ElementId, InteractiveElement, MouseButton, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Task, Window, canvas, div,
};
use crate::controls::{self, Arrows, Ink};

use super::{CONTROL_HEIGHT, Common, SMALL_CONTROL_HEIGHT, control_ink, later};
use super::menu::{Menu, MenuAnchor, MenuItem, show_menu};

type OnBool = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>;

// MARK: On and off

/// The size of a switch.
pub const SWITCH_SIZE: (f32, f32) = controls::SWITCH;
/// The size of a check box.
pub const CHECKBOX_SIZE: f32 = controls::TICK;
/// Where a check box's label starts, from the box's left edge.
pub const CHECKBOX_LABEL_OFFSET: f32 = CHECKBOX_SIZE + controls::TICK_GAP;

/// What a switch and a check box share.
struct OnOff {
    common: Common,
    on: Rc<Cell<bool>>,
    name: RefCell<SharedString>,
    on_change: OnBool,
}

impl OnOff {
    fn new(on: bool, window: &Window, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        OnOff { common: Common::new(window), on: Rc::new(Cell::new(on)), name: RefCell::default(), on_change: Rc::new(on_change) }
    }

    fn flip(&self) -> impl Fn(&mut Window, &mut App) + 'static {
        let (handle, on, on_change) = (self.common.window, self.on.clone(), self.on_change.clone());
        move |window, cx| {
            let now = !on.get();
            // It shows its new state at once.
            on.set(now);
            window.refresh();
            let on_change = on_change.clone();
            later(handle, cx, move |window, cx| on_change(now, window, cx));
        }
    }

    fn perform_click(&self, cx: &mut App) {
        if self.common.enabled.get() {
            let flip = self.flip();
            later(self.common.window, cx, move |window, cx| flip(window, cx));
        }
    }

    fn element(&self, size: (f32, f32), draw: impl FnOnce(bool, bool, SharedString, &Ink) -> Stateful<Div>, window: &mut Window, cx: &mut App) -> Div {
        let enabled = self.common.enabled.get();
        let mut control = draw(self.on.get(), enabled, self.name.borrow().clone(), &control_ink(window));
        if enabled {
            let flip = self.flip();
            control = control.on_click(move |_, window, cx| flip(window, cx));
        }
        self.common.place(size.0, size.1, control, window, cx)
    }
}

macro_rules! on_off {
    ($type:ident) => {
        impl $type {
            pub fn is_on(&self) -> bool {
                self.0.on.get()
            }

            /// Sets the state from the model, without telling of a change.
            pub fn set_on(&self, on: bool) {
                self.0.on.set(on);
            }

            pub fn set_enabled(&self, enabled: bool) {
                self.0.common.enabled.set(enabled);
            }

            pub fn is_enabled(&self) -> bool {
                self.0.common.enabled.get()
            }

            pub fn set_tooltip(&self, text: Option<&str>) {
                self.0.common.set_tooltip(text);
            }

            /// What VoiceOver reads.
            pub fn set_name(&self, name: &str) {
                if *self.0.name.borrow() != name {
                    *self.0.name.borrow_mut() = name.to_string().into();
                }
            }

            /// Clicks it, for probes and tests.
            pub fn perform_click(&self, cx: &mut App) {
                self.0.perform_click(cx);
            }
        }
    };
}

/// `Toggle` with the switch style.
pub struct SwitchControl(OnOff, Cell<Option<Rgba>>);

pub fn switch(on: bool, window: &Window, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> SwitchControl {
    SwitchControl(OnOff::new(on, window, on_change), Cell::default())
}

on_off!(SwitchControl);

impl SwitchControl {
    /// `.tint(color)`.
    pub fn set_tint(&self, tint: Option<Rgba>) {
        self.1.set(tint);
    }

    pub fn element(&self, window: &mut Window, cx: &mut App) -> Div {
        let tint = self.1.get().map(Into::into);
        self.0.element(SWITCH_SIZE, |on, able, name, ink| controls::switch_of("switch", on, tint, able, name, ink), window, cx)
    }
}

/// `Toggle` in its automatic style outside a form: the box alone. The label is the caller's; a click
/// on it is to call the model as the box does.
pub struct CheckBoxControl(OnOff);

pub fn checkbox(on: bool, window: &Window, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> CheckBoxControl {
    CheckBoxControl(OnOff::new(on, window, on_change))
}

on_off!(CheckBoxControl);

impl CheckBoxControl {
    pub fn element(&self, window: &mut Window, cx: &mut App) -> Div {
        let size = (CHECKBOX_SIZE, CHECKBOX_SIZE);
        self.0.element(size, |on, able, name, ink| controls::check("check", on, able, name, ink), window, cx)
    }
}

// MARK: Pop-up and pull-down

/// The width a pop-up button takes for this title.
pub fn pop_up_width(title: &str, small: bool, window: &Window) -> f32 {
    f32::from(controls::menu_button_size(super::button_title_width(title, small, window), small).width)
}

/// `Picker` with the menu style (a pop-up button: it shows the value in use) or `Menu(title)` (a
/// pull-down: it shows its title). The menu is the system's.
pub struct PopUpControl {
    common: Common,
    small: bool,
    pulls_down: bool,
    /// The title of a pull-down.
    title: RefCell<SharedString>,
    items: Rc<RefCell<Vec<String>>>,
    selected: Rc<Cell<Option<usize>>>,
    width: Cell<Option<f32>>,
    /// The tool tip of every item.
    item_help: Cell<Option<&'static str>>,
    on_choose: OnIndex,
}

pub fn pop_up(items: &[&str], selected: Option<usize>, small: bool, window: &Window, on_choose: impl Fn(usize, &mut Window, &mut App) + 'static) -> PopUpControl {
    PopUpControl {
        common: Common::new(window),
        small,
        pulls_down: false,
        title: RefCell::default(),
        items: Rc::new(RefCell::new(items.iter().map(|item| item.to_string()).collect())),
        selected: Rc::new(Cell::new(selected)),
        width: Cell::new(None),
        item_help: Cell::new(None),
        on_choose: Rc::new(on_choose),
    }
}

/// `Menu(title) { … }`: `on_choose` gets the index into the items of the last
/// [`PopUpControl::set_menu`].
pub fn pull_down(window: &Window, on_choose: impl Fn(usize, &mut Window, &mut App) + 'static) -> PopUpControl {
    PopUpControl { pulls_down: true, ..pop_up(&[], None, false, window, on_choose) }
}

impl PopUpControl {
    pub fn selected(&self) -> Option<usize> {
        self.selected.get()
    }

    /// Sets the selection from the model, without telling of a choice.
    pub fn set_selected(&self, selected: Option<usize>) {
        self.selected.set(selected);
    }

    /// Replaces the items and selects one, without telling of a choice.
    pub fn set_items(&self, items: &[String], selected: Option<usize>) {
        if *self.items.borrow() != items {
            *self.items.borrow_mut() = items.to_vec();
        }
        self.set_selected(selected);
    }

    /// The title and the items of a pull-down.
    pub fn set_menu(&self, title: &str, items: &[String]) {
        *self.title.borrow_mut() = title.to_string().into();
        self.set_items(items, None);
    }

    /// The tool tip of its items.
    pub fn set_item_help(&self, help: &'static str) {
        self.item_help.set(Some(help));
    }

    /// The title it shows: of the item in use, or its own.
    pub fn title(&self) -> SharedString {
        if self.pulls_down {
            return self.title.borrow().clone();
        }
        self.selected.get().and_then(|index| self.items.borrow().get(index).cloned()).unwrap_or_default().into()
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.common.enabled.set(enabled);
    }

    pub fn is_enabled(&self) -> bool {
        self.common.enabled.get()
    }

    /// The width a row gives it; `None`: what its title needs, as SwiftUI does.
    pub fn set_width(&self, width: Option<f32>) {
        self.width.set(width);
    }

    pub fn set_tooltip(&self, text: Option<&str>) {
        self.common.set_tooltip(text);
    }

    pub fn layout_size(&self, window: &Window) -> (f32, f32) {
        let width = self.width.get().unwrap_or_else(|| pop_up_width(&self.title(), self.small, window));
        (width, if self.small { SMALL_CONTROL_HEIGHT } else { CONTROL_HEIGHT })
    }

    /// Chooses an item as the user does from the menu: for probes and tests.
    pub fn choose(&self, index: usize, cx: &mut App) {
        self.selected.set((!self.pulls_down).then_some(index));
        let on_choose = self.on_choose.clone();
        later(self.common.window, cx, move |window, cx| on_choose(index, window, cx));
    }

    pub fn element(&self, window: &mut Window, cx: &mut App) -> Div {
        let enabled = self.is_enabled();
        let (width, height) = self.layout_size(window);
        let arrows = if self.pulls_down { Arrows::Down } else { Arrows::UpDown };
        let button = controls::menu_button("menu", self.title(), arrows, width, self.small, enabled, &control_ink(window));
        let button = button.when(enabled, |button| {
            let (items, selected, on_choose, pulls_down) = (self.items.clone(), self.selected.clone(), self.on_choose.clone(), self.pulls_down);
            let help = self.item_help.get();
            opens_menu(button, move |bounds, window, cx| {
                let mut menu = Menu::new();
                for (index, title) in items.borrow().iter().enumerate() {
                    let (selected, on_choose) = (selected.clone(), on_choose.clone());
                    let item = MenuItem::new(title.clone()).on_select(move |window, cx| {
                        selected.set((!pulls_down).then_some(index));
                        on_choose(index, window, cx);
                    });
                    menu = menu.item(match help {
                        Some(help) => item.help(help),
                        None => item,
                    });
                }
                let anchor = if pulls_down {
                    MenuAnchor::PullDown { bounds }
                } else {
                    MenuAnchor::PopUp { bounds, selected: selected.get().unwrap_or(0) }
                };
                show_menu(menu, anchor, window, cx);
            })
        });
        self.common.place(width, height, button, window, cx)
    }
}

/// Calls `open` with the element's bounds when the mouse goes down on it, as a pop-up button opens
/// its menu, and when VoiceOver presses it.
fn opens_menu(button: Stateful<Div>, open: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let at = Rc::new(Cell::new(Bounds::default()));
    let (seen, pressed, open) = (at.clone(), at.clone(), Rc::new(open));
    let by_mouse = open.clone();
    button
        .child(canvas(move |bounds, _, _| seen.set(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .on_mouse_down(MouseButton::Left, move |_, window, cx| by_mouse(pressed.get(), window, cx))
        .on_a11y_action(gpui_kit::AccessibleAction::Click, move |_, window, cx| open(at.get(), window, cx))
}

// MARK: Segmented

/// `Picker(…).pickerStyle(.segmented)`.
pub struct SegmentedControl {
    common: Common,
    small: bool,
    titles: RefCell<Vec<SharedString>>,
    selected: Rc<Cell<Option<usize>>>,
    width: Cell<Option<f32>>,
    on_choose: OnIndex,
}

pub fn segmented(titles: &[&str], selected: Option<usize>, small: bool, window: &Window, on_choose: impl Fn(usize, &mut Window, &mut App) + 'static) -> SegmentedControl {
    SegmentedControl {
        common: Common::new(window),
        small,
        titles: RefCell::new(titles.iter().map(|title| title.to_string().into()).collect()),
        selected: Rc::new(Cell::new(selected)),
        width: Cell::new(None),
        on_choose: Rc::new(on_choose),
    }
}

impl SegmentedControl {
    pub fn selected(&self) -> Option<usize> {
        self.selected.get()
    }

    /// Sets the selection from the model, without telling of a choice.
    pub fn set_selected(&self, selected: Option<usize>) {
        self.selected.set(selected);
    }

    pub fn set_title(&self, index: usize, title: &str) {
        if self.titles.borrow()[index] != title {
            self.titles.borrow_mut()[index] = title.to_string().into();
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.common.enabled.set(enabled);
    }

    pub fn is_enabled(&self) -> bool {
        self.common.enabled.get()
    }

    /// The width a row gives it; `None`: its own (`.fixedSize()`).
    pub fn set_width(&self, width: Option<f32>) {
        self.width.set(width);
    }

    pub fn set_tooltip(&self, text: Option<&str>) {
        self.common.set_tooltip(text);
    }

    /// The width of each segment: equal ones, and in a small control without a given width each its own.
    fn widths(&self, window: &Window) -> Vec<f32> {
        let titles = self.titles.borrow();
        let own: Vec<f32> =
            titles.iter().map(|title| controls::segment_width(super::button_title_width(title, self.small, window), self.small)).collect();
        match self.width.get() {
            Some(width) => vec![width / titles.len() as f32; titles.len()],
            None if self.small => own,
            None => vec![own.iter().copied().fold(0.0, f32::max); titles.len()],
        }
    }

    pub fn layout_size(&self, window: &Window) -> (f32, f32) {
        (self.widths(window).iter().sum(), if self.small { SMALL_CONTROL_HEIGHT } else { CONTROL_HEIGHT })
    }

    /// Chooses a segment as a click does: for probes and tests.
    pub fn choose(&self, index: usize, cx: &mut App) {
        self.selected.set(Some(index));
        let on_choose = self.on_choose.clone();
        later(self.common.window, cx, move |window, cx| on_choose(index, window, cx));
    }

    pub fn element(&self, window: &mut Window, cx: &mut App) -> Div {
        let enabled = self.is_enabled();
        let (width, height) = self.layout_size(window);
        let (track, parts) = controls::segments("segments", &self.titles.borrow(), &self.widths(window), self.selected.get(), self.small, enabled, &control_ink(window));
        let parts: Vec<_> = parts
            .into_iter()
            .enumerate()
            .map(|(index, part)| {
                let (handle, selected, on_choose) = (self.common.window, self.selected.clone(), self.on_choose.clone());
                part.when(enabled, |part| {
                    part.on_click(move |_, window, cx| {
                        selected.set(Some(index));
                        window.refresh();
                        let on_choose = on_choose.clone();
                        later(handle, cx, move |window, cx| on_choose(index, window, cx));
                    })
                })
            })
            .collect();
        self.common.place(width, height, track.children(parts), window, cx)
    }
}

// MARK: Stepper

/// The size of a stepper.
pub const STEPPER_SIZE: (f32, f32) = controls::STEPPER;

/// `Stepper(…).labelsHidden()`: `on_step` gets 1 or -1, again and again while the mouse is held.
pub struct StepperControl {
    common: Common,
    can_step: Rc<Cell<(bool, bool)>>,
    /// The steps that go on while the mouse button is held.
    held: Rc<RefCell<Option<Task<()>>>>,
    on_step: Rc<dyn Fn(i64, &mut Window, &mut App)>,
}

/// How long the button is held before the steps go on, and how fast they come (AppKit's
/// `NSControl` period, `getPeriodicDelay:interval:`).
const REPEAT_AFTER: Duration = Duration::from_millis(400);
const REPEAT_EVERY: Duration = Duration::from_millis(75);

pub fn stepper(window: &Window, on_step: impl Fn(i64, &mut Window, &mut App) + 'static) -> StepperControl {
    StepperControl {
        common: Common::new(window),
        can_step: Rc::new(Cell::new((true, true))),
        held: Rc::default(),
        on_step: Rc::new(on_step),
    }
}

impl StepperControl {
    pub fn set_enabled(&self, enabled: bool) {
        self.common.enabled.set(enabled);
    }

    pub fn is_enabled(&self) -> bool {
        self.common.enabled.get()
    }

    /// Whether a step up and a step down change anything (the ends of the range).
    pub fn set_can_step(&self, can_step: (bool, bool)) {
        self.can_step.set(can_step);
    }

    /// One step, for probes and tests.
    pub fn step(&self, delta: i64, cx: &mut App) {
        let on_step = self.on_step.clone();
        later(self.common.window, cx, move |window, cx| on_step(delta, window, cx));
    }

    pub fn element(&self, window: &mut Window, cx: &mut App) -> Div {
        let enabled = self.is_enabled();
        let can = self.can_step.get();
        let can = (enabled && can.0, enabled && can.1);
        let (frame, up, down) = controls::stepper_of("up", "down", can, &control_ink(window));
        let half = |half: Stateful<Div>, delta: i64, able: bool| {
            half.when(able, |half| {
                let (handle, can_step, held, on_step) = (self.common.window, self.can_step.clone(), self.held.clone(), self.on_step.clone());
                let by_voice = on_step.clone();
                half.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    let (can_step, on_step) = (can_step.clone(), on_step.clone());
                    *held.borrow_mut() = Some(cx.spawn(async move |cx| {
                        let mut wait = REPEAT_AFTER;
                        loop {
                            let able = if delta > 0 { can_step.get().0 } else { can_step.get().1 };
                            let on_step = on_step.clone();
                            if !able || cx.update(|cx| handle.update(cx, |_, window, cx| on_step(delta, window, cx))).is_err() {
                                return;
                            }
                            cx.background_executor().timer(wait).await;
                            wait = REPEAT_EVERY;
                        }
                    }));
                })
                .on_a11y_action(gpui_kit::AccessibleAction::Click, move |_, window, cx| by_voice(delta, window, cx))
            })
        };
        let (released, let_go) = (self.held.clone(), self.held.clone());
        let control = frame
            .on_mouse_up(MouseButton::Left, move |_, _, _| drop(released.borrow_mut().take()))
            .on_mouse_up_out(MouseButton::Left, move |_, _, _| drop(let_go.borrow_mut().take()))
            .child(half(up, 1, can.0))
            .child(half(down, -1, can.1));
        self.common.place(STEPPER_SIZE.0, STEPPER_SIZE.1, control, window, cx)
    }
}

// MARK: Progress

/// The size of the spinner.
pub const SPINNER_SIZE: f32 = controls::SPINNER;

/// `ProgressView().controlSize(.small)`: it turns for as long as it is drawn.
pub fn spinner(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let ink = control_ink(window);
    controls::turning(id, &ink, window, cx)
}

/// `ProgressView(value:)`, in the middle of the 18 points a row gives it.
pub fn progress_bar(value: f64, width: f32, window: &Window) -> Div {
    div().h(gpui_kit::px(18.0)).flex().items_center().child(controls::progress(value as f32, width, &control_ink(window)))
}
