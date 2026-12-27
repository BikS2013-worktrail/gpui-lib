//! System menus (`NSMenu`) opened from GPUI elements: SwiftUI's `.contextMenu`, `Menu { }` (a
//! pull-down) and the menu of a `Picker` (a pop-up).
//!
//! The menu is AppKit's: its look, keyboard navigation, type-to-select, scrolling, submenus,
//! VoiceOver and placement on the screen are the system's by construction. A pop-up and a
//! pull-down are placed by `NSPopUpButtonCell.performClickWithFrame:inView:`, which is what an
//! `NSPopUpButton` itself calls: the selected item lands over the face, as for SwiftUI's `Picker`.
//!
//! `crate::menu` is the other way to a menu: lines that carry an action of GPUI, for an application that hears
//! its menus as actions. Here a line carries what it runs.
//!
//! The menu is tracked in AppKit's own nested run loop. [`show_menu`] starts it from a spawned
//! task, so GPUI is not borrowed while the menu is open, and runs the chosen item's callback after
//! the menu closed. While a menu is open GPUI tasks and timers wait (as SwiftUI's do).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::{App, Bounds, Pixels, Point, Window};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSControlStateValueOn, NSImage, NSMenu, NSMenuItem, NSPopUpButtonCell};
use objc2_foundation::{NSPoint, NSString};

use crate::appkit::{ns_view, view_rect};

type Callback = Rc<dyn Fn(&mut Window, &mut App)>;

enum Kind {
    Action { title: String, enabled: bool, checked: bool, symbol: Option<String>, help: Option<String>, on_select: Option<Callback> },
    Separator,
    Header(String),
    Submenu { title: String, menu: Menu },
}

/// One item of a [`Menu`].
pub struct MenuItem(Kind);

impl MenuItem {
    /// `Button(title) { … }` inside a menu.
    pub fn new(title: impl Into<String>) -> Self {
        MenuItem(Kind::Action { title: title.into(), enabled: true, checked: false, symbol: None, help: None, on_select: None })
    }

    /// `Divider()`.
    pub fn separator() -> Self {
        MenuItem(Kind::Separator)
    }

    /// `Section(title)`: a section header (macOS 14).
    pub fn header(title: impl Into<String>) -> Self {
        MenuItem(Kind::Header(title.into()))
    }

    /// `Menu(title) { … }` inside a menu.
    pub fn submenu(title: impl Into<String>, menu: Menu) -> Self {
        MenuItem(Kind::Submenu { title: title.into(), menu })
    }

    /// What runs after the menu closed when this item was chosen.
    pub fn on_select(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        if let Kind::Action { on_select, .. } = &mut self.0 {
            *on_select = Some(Rc::new(callback));
        }
        self
    }

    /// `.disabled(_)`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        if let Kind::Action { enabled, .. } = &mut self.0 {
            *enabled = !disabled;
        }
        self
    }

    /// The check mark of a `Toggle` or of the current `Picker` value. A pop-up anchor checks its
    /// selected item by itself.
    pub fn checked(mut self, on: bool) -> Self {
        if let Kind::Action { checked, .. } = &mut self.0 {
            *checked = on;
        }
        self
    }

    /// `.help(text)`: the tool tip of the item.
    pub fn help(mut self, text: impl Into<String>) -> Self {
        if let Kind::Action { help, .. } = &mut self.0 {
            *help = Some(text.into());
        }
        self
    }

    /// `Label(title, systemImage: name)`: an SF Symbol before the title.
    pub fn symbol(mut self, name: impl Into<String>) -> Self {
        if let Kind::Action { symbol, .. } = &mut self.0 {
            *symbol = Some(name.into());
        }
        self
    }
}

/// A menu: items in order.
#[derive(Default)]
pub struct Menu {
    items: Vec<MenuItem>,
}

impl Menu {
    pub fn new() -> Self {
        Menu::default()
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }
}

/// Where a menu opens.
pub enum MenuAnchor {
    /// `.contextMenu`: the menu's top-left corner at a point of the window (the mouse position of
    /// the right click), in GPUI window coordinates.
    Context(Point<Pixels>),
    /// A `Picker`: over the face at `bounds` (window coordinates), item `selected` over it and
    /// checked. Give the bounds of the pop-up's alignment rectangle (20 points tall at regular size).
    PopUp { bounds: Bounds<Pixels>, selected: usize },
    /// `Menu { }`: below the button at `bounds` (window coordinates).
    PullDown { bounds: Bounds<Pixels> },
}

struct TargetIvars {
    selected: Cell<isize>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GpuiLibKeptMenuTarget"]
    #[ivars = TargetIvars]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(menuItemChosen:))]
        fn menu_item_chosen(&self, sender: &NSMenuItem) {
            self.ivars().selected.set(sender.tag());
        }
    }
);

thread_local! {
    static OPEN_MENU: RefCell<Option<Retained<NSMenu>>> = const { RefCell::new(None) };
}

/// The menu that is being tracked now, if any: for probes and tests (`cancelTracking`,
/// `performActionForItemAtIndex`), from [`crate::appkit::after_delay_in_common_modes`].
pub fn open_menu() -> Option<Retained<NSMenu>> {
    OPEN_MENU.with(|open| open.borrow().clone())
}

fn build(menu: &Menu, target: &MenuTarget, callbacks: &mut Vec<Option<Callback>>, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let ns_menu = NSMenu::new(mtm);
    // The items say themselves whether they are enabled.
    ns_menu.setAutoenablesItems(false);
    for item in &menu.items {
        match &item.0 {
            Kind::Separator => ns_menu.addItem(&NSMenuItem::separatorItem(mtm)),
            Kind::Header(title) => ns_menu.addItem(&NSMenuItem::sectionHeaderWithTitle(&NSString::from_str(title), mtm)),
            Kind::Submenu { title, menu } => {
                let ns_item = NSMenuItem::new(mtm);
                ns_item.setTitle(&NSString::from_str(title));
                ns_item.setSubmenu(Some(&build(menu, target, callbacks, mtm)));
                ns_menu.addItem(&ns_item);
            }
            Kind::Action { title, enabled, checked, symbol, help, on_select } => {
                let ns_item = NSMenuItem::new(mtm);
                ns_item.setTitle(&NSString::from_str(title));
                ns_item.setEnabled(*enabled);
                if *checked {
                    ns_item.setState(NSControlStateValueOn);
                }
                if let Some(name) = symbol {
                    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None);
                    ns_item.setImage(image.as_deref());
                }
                if let Some(help) = help {
                    ns_item.setToolTip(Some(&NSString::from_str(help)));
                }
                ns_item.setTag(callbacks.len() as isize);
                callbacks.push(on_select.clone());
                unsafe {
                    ns_item.setTarget(Some(target as &AnyObject));
                    ns_item.setAction(Some(sel!(menuItemChosen:)));
                }
                ns_menu.addItem(&ns_item);
            }
        }
    }
    ns_menu
}

/// Opens `menu` at `anchor` in `window` and, after it closed, runs the chosen item's callback.
pub fn show_menu(menu: Menu, anchor: MenuAnchor, window: &mut Window, cx: &mut App) {
    let Some(view) = ns_view(window) else { return };
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let target = MenuTarget::alloc(mtm).set_ivars(TargetIvars { selected: Cell::new(-1) });
        let target: Retained<MenuTarget> = unsafe { msg_send![super(target), init] };
        let mut callbacks = Vec::new();
        let ns_menu = build(&menu, &target, &mut callbacks, mtm);
        OPEN_MENU.with(|open| *open.borrow_mut() = Some(ns_menu.clone()));
        match anchor {
            MenuAnchor::Context(position) => {
                let rect = view_rect(&view, Bounds::new(position, gpui_kit::size(gpui_kit::px(0.0), gpui_kit::px(0.0))));
                ns_menu.popUpMenuPositioningItem_atLocation_inView(None, NSPoint::new(rect.origin.x, rect.origin.y), Some(&view));
            }
            MenuAnchor::PopUp { bounds, selected } => {
                let cell = NSPopUpButtonCell::initTextCell_pullsDown(NSPopUpButtonCell::alloc(mtm), &NSString::new(), false);
                cell.setMenu(Some(&ns_menu));
                cell.selectItemAtIndex(selected as isize);
                cell.performClickWithFrame_inView(view_rect(&view, bounds), &view);
            }
            MenuAnchor::PullDown { bounds } => {
                // A pull-down shows its first item as the button's title and leaves it out of the menu.
                let title = NSMenuItem::new(mtm);
                ns_menu.insertItem_atIndex(&title, 0);
                let cell = NSPopUpButtonCell::initTextCell_pullsDown(NSPopUpButtonCell::alloc(mtm), &NSString::new(), true);
                cell.setMenu(Some(&ns_menu));
                cell.performClickWithFrame_inView(view_rect(&view, bounds), &view);
            }
        }
        OPEN_MENU.with(|open| *open.borrow_mut() = None);
        let chosen = target.ivars().selected.get();
        let callback = (chosen >= 0).then(|| callbacks.get(chosen as usize).cloned().flatten()).flatten();
        let _ = cx.update(|cx| {
            handle.update(cx, |_, window, cx| {
                if let Some(callback) = callback {
                    callback(window, cx);
                }
                // The window did not paint while AppKit tracked the menu.
                window.refresh();
            })
        });
    })
    .detach();
}
