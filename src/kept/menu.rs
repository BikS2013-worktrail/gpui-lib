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

use std::rc::Rc;

use gpui_kit::{App, Bounds, Pixels, Point, Window};

#[cfg(target_os = "macos")]
pub use mac::{open_menu, show_menu};
#[cfg(not(target_os = "macos"))]
pub use other::show_menu;
#[cfg(not(target_os = "macos"))]
pub(super) use other::hear;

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
    size: Option<f32>,
}

impl Menu {
    pub fn new() -> Self {
        Menu::default()
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The point size of the lines' words: 11 for the menu of a small control. macOS only.
    pub fn font_size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}

/// Where a menu opens.
pub enum MenuAnchor {
    /// `.contextMenu`: the menu's top-left corner at a point of the window (the mouse position of
    /// the right click), in GPUI window coordinates.
    Context(Point<Pixels>),
    /// The same with the application's own lines alone. AppKit adds AutoFill, Services and Writing Tools to a menu
    /// shown for a view that takes text, which GPUI's always is; SwiftUI's `.contextMenu` has none of them.
    OwnContext(Point<Pixels>),
    /// A `Picker`: over the face at `bounds` (window coordinates), item `selected` over it and
    /// checked. Give the bounds of the pop-up's alignment rectangle (20 points tall at regular size).
    PopUp { bounds: Bounds<Pixels>, selected: usize },
    /// `Menu { }`: below the button at `bounds` (window coordinates).
    PullDown { bounds: Bounds<Pixels> },
}

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::{Cell, RefCell};

    use gpui_kit::{App, Bounds, Window};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject};
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{NSControlStateValueOn, NSImage, NSMenu, NSMenuItem, NSPopUpButtonCell};
    use objc2_foundation::{NSPoint, NSString};

    use super::{Callback, Kind, Menu, MenuAnchor};
    use crate::appkit::{ns_view, view_rect};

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
        if let Some(size) = menu.size {
            unsafe { ns_menu.setFont(Some(&objc2_app_kit::NSFont::menuFontOfSize(size as f64))) };
        }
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

    /// AppKit's own way to a context menu, with a press of the right button at the pointer (so that its release does
    /// not close the menu), for the view around GPUI's.
    fn own_context(menu: &NSMenu, view: &objc2_app_kit::NSView, position: gpui_kit::Point<gpui_kit::Pixels>) {
        use objc2_app_kit::NSView;
        let Some(window) = view.window() else { return };
        let at = view_rect(view, Bounds::new(position, gpui_kit::size(gpui_kit::px(0.0), gpui_kit::px(0.0)))).origin;
        unsafe {
            let in_window: NSPoint = msg_send![view, convertPoint: at, toView: std::ptr::null::<NSView>()];
            let number: isize = msg_send![&*window, windowNumber];
            let info: Retained<AnyObject> = msg_send![objc2::class!(NSProcessInfo), processInfo];
            let timestamp: f64 = msg_send![&*info, systemUptime];
            let event: Option<Retained<AnyObject>> = msg_send![
                objc2::class!(NSEvent),
                mouseEventWithType: 3usize, // NSEventTypeRightMouseDown
                location: in_window,
                modifierFlags: 0usize,
                timestamp: timestamp,
                windowNumber: number,
                context: std::ptr::null::<AnyObject>(),
                eventNumber: 0isize,
                clickCount: 1isize,
                pressure: 1.0f32
            ];
            let Some(event) = event else { return };
            let _: () = msg_send![menu, setAllowsContextMenuPlugIns: false];
            if msg_send![menu, respondsToSelector: sel!(setAutomaticallyInsertsWritingToolsItems:)] {
                let _: () = msg_send![menu, setAutomaticallyInsertsWritingToolsItems: false];
            }
            let around = view.superview();
            let shown_for: &NSView = around.as_deref().unwrap_or(view);
            let _: () = msg_send![objc2::class!(NSMenu), popUpContextMenu: menu, withEvent: &*event, forView: shown_for];
        }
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
                MenuAnchor::OwnContext(position) => own_context(&ns_menu, &view, position),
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
}

/// Off macOS the menu is the system's own too, where the kit has one (Windows: a Win32 pop-up menu; elsewhere the
/// kit draws it in the window). The kit's menu sends an action of GPUI, so each line that runs something is given a
/// number, and the number is heard once for the whole application ([`hear`], from `kept::init`).
///
/// What the system's menu of macOS has and this one lacks: a pop-up's line in use does not open over the face (the
/// menu opens under it, the line checked), a line has no symbol, no tool tip, and a section's heading is a line that
/// cannot be chosen. A line that is checked and disabled is shown disabled only.
#[cfg(not(target_os = "macos"))]
mod other {
    use std::cell::RefCell;

    use gpui_kit::component::native_menu::NativeMenu;
    use gpui_kit::{Action, AnyWindowHandle, App, Window, point};

    use super::{Callback, Kind, Menu, MenuAnchor};

    /// The line of the open menu that was chosen: its place among the lines that run something.
    #[derive(Clone, PartialEq, Debug, Action)]
    #[action(namespace = gpui_lib_kept_menu, no_json)]
    pub struct Chosen(pub usize);

    thread_local! {
        /// The window of the menu last shown and what each of its lines runs.
        static LINES: RefCell<Option<(AnyWindowHandle, Vec<Option<Callback>>)>> = const { RefCell::new(None) };
    }

    /// Hears the line chosen in a menu, for every window. Once, at start.
    pub fn hear(cx: &mut App) {
        cx.on_action(|chosen: &Chosen, cx| {
            let Some((window, lines)) = LINES.with(|lines| lines.borrow_mut().take()) else { return };
            let callback = lines.get(chosen.0).cloned().flatten();
            // An error: the window is gone, and nobody is left to tell.
            let _ = window.update(cx, |_, window, cx| {
                if let Some(callback) = callback {
                    callback(window, cx);
                }
                window.refresh();
            });
        });
    }

    fn build(menu: &Menu, selected: Option<usize>, callbacks: &mut Vec<Option<Callback>>) -> NativeMenu {
        let mut native = NativeMenu::new();
        for (at, item) in menu.items.iter().enumerate() {
            native = match &item.0 {
                Kind::Separator => native.separator(),
                Kind::Header(title) => native.menu_with_disabled(title.clone(), true, Box::new(Chosen(usize::MAX))),
                Kind::Submenu { title, menu } => native.submenu(title.clone(), build(menu, None, callbacks)),
                Kind::Action { title, enabled, checked, on_select, .. } => {
                    let action = Box::new(Chosen(callbacks.len()));
                    callbacks.push(on_select.clone());
                    if !enabled {
                        native.menu_with_disabled(title.clone(), true, action)
                    } else {
                        native.menu_with_check(title.clone(), *checked || selected == Some(at), action)
                    }
                }
            };
        }
        native
    }

    /// Opens `menu` at `anchor` in `window` and, after it closed, runs the chosen item's callback.
    pub fn show_menu(menu: Menu, anchor: MenuAnchor, window: &mut Window, cx: &mut App) {
        let (at, selected) = match anchor {
            MenuAnchor::Context(position) | MenuAnchor::OwnContext(position) => (position, None),
            MenuAnchor::PopUp { bounds, selected } => (point(bounds.left(), bounds.bottom()), Some(selected)),
            MenuAnchor::PullDown { bounds } => (point(bounds.left(), bounds.bottom()), None),
        };
        let mut callbacks = Vec::new();
        let native = build(&menu, selected, &mut callbacks);
        LINES.with(|lines| *lines.borrow_mut() = Some((window.window_handle(), callbacks)));
        native.show(at, window, cx);
    }
}
