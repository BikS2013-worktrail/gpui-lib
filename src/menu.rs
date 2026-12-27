//! The system's own menu at a place of the window, made of `chrome::Entry` lines: what SwiftUI's `Menu`, `Picker`
//! and `.contextMenu` show. The kit's `NativeMenu` has a line's words, its check and a picture read from a file;
//! the Swift app's menus also have the SF Symbol before a line that is checked, a second line under the words
//! (`Label { Text; Text }`), headings of sections (`Section("…")`), the hint of a line (`.help`), and a pop-up
//! button's menu opens with the line in use over the button. So the menu is built here with AppKit itself
//! (`NSMenu`): the symbol is the system's own image,
//! tinted by the menu as its words are.
//!
//! The menu is tracked away from GPUI's call stack (a task of the foreground), as the kit's menu is: nothing of the
//! application is borrowed while it is open. The action of the chosen line is dispatched to the window.

use crate::chrome::Entry;
use gpui_kit::{App, Pixels, Point, Window};

/// Shows the menu at `at` (the window's coordinates). `over`: the top-level line (by its place among `entries`)
/// that stands at that point when the menu opens, as a pop-up button's menu does with the value in use.
pub fn show(entries: Vec<Entry>, at: Point<Pixels>, over: Option<usize>, size: Option<f32>, window: &mut Window, cx: &mut App) {
    if entries.is_empty() {
        return;
    }
    // What was asked to be shown is kept where a test reads it (a test's window has no menu of the system).
    let lines = crate::chrome::said(&entries);
    let actions = entries.iter().map(|entry| match entry {
        Entry::Item { action, disabled: false, .. } => Some(action.boxed_clone()),
        _ => None,
    });
    cx.set_global(Asked { lines, actions: actions.collect(), over, size, symbols: crate::chrome::symbols(&entries) });
    #[cfg(target_os = "macos")]
    mac::show(entries, at, over, size, window, cx);
    #[cfg(not(target_os = "macos"))]
    {
        // The kit's menu: the system's own on Windows, drawn in the window elsewhere. It has a line's words, its
        // check and whether it can be chosen; not the symbol, the second line, the hint, the small size, nor the
        // line in use over the button (the menu opens at the point, that line checked).
        let _ = (over, size);
        other(entries).show(at, window, cx);
    }
}

#[cfg(not(target_os = "macos"))]
fn other(entries: Vec<Entry>) -> gpui_kit::component::native_menu::NativeMenu {
    gpui_kit::actions!(gpui_lib_menu, [Heading]);
    let mut menu = gpui_kit::component::native_menu::NativeMenu::new();
    for entry in entries {
        menu = match entry {
            Entry::Separator => menu.separator(),
            Entry::Header(words) => menu.menu_with_disabled(words, true, Box::new(Heading)),
            Entry::Sub { label, entries } => menu.submenu(label, other(entries)),
            Entry::Item { label, action, disabled: true, .. } => menu.menu_with_disabled(label, true, action),
            Entry::Item { label, action, checked, .. } => menu.menu_with_check(label, checked, action),
        };
    }
    menu
}

/// Set by an application whose right-click menus are the system's context menu, opened by the click itself.
struct AtClick;

impl gpui_kit::Global for AtClick {}

/// Asks that a menu shown while a press of the right button is being handled be the system's context menu: AppKit
/// places it beside the pointer, with no line lit (SwiftUI's `.contextMenu`). Without this call every menu opens
/// at the point it is given. Said once, when the application starts.
pub fn context_menus_at_click(cx: &mut App) {
    cx.set_global(AtClick);
}

/// Where a window's lines are heard when nothing in it has the keys (a click on a button may leave it so): an
/// action is dispatched from what has the keys upwards, and with nothing there it would reach no one.
#[derive(Default)]
pub struct Homes(pub std::collections::HashMap<gpui_kit::WindowId, gpui_kit::FocusHandle>);

impl gpui_kit::Global for Homes {}

/// Said by a window as it draws: the part of it that hears a menu's line when nothing has the keys.
pub fn home(window: &Window, handle: &gpui_kit::FocusHandle, cx: &mut App) {
    let id = window.window_handle().window_id();
    if cx.try_global::<Homes>().is_none_or(|homes| homes.0.get(&id) != Some(handle)) {
        cx.default_global::<Homes>().0.insert(id, handle.clone());
    }
}

/// A chosen line's action: from what has the keys, or what had them when the menu was asked for, or the window's
/// home.
pub fn dispatch(action: Box<dyn gpui_kit::Action>, had: Option<gpui_kit::FocusHandle>, window: &mut Window, cx: &mut App) {
    if window.focused(cx).is_some() {
        window.dispatch_action(action, cx);
        return;
    }
    let home = cx.try_global::<Homes>().and_then(|homes| homes.0.get(&window.window_handle().window_id()).cloned());
    match had.or(home) {
        Some(handle) => handle.dispatch_action(&*action, window, cx),
        None => window.dispatch_action(action, cx),
    }
}

/// Puts the system's gear beside "Settings…" of the application's menu (after the menus were set).
pub fn gear() {
    #[cfg(target_os = "macos")]
    mac::gear();
}

/// The menu last asked for in a run of the tests: its lines as `chrome::said` writes them, the action of each
/// top-level line that can be chosen, and the line that opens over the button.
pub struct Asked {
    pub lines: Vec<String>,
    pub actions: Vec<Option<Box<dyn gpui_kit::Action>>>,
    pub over: Option<usize>,
    /// The size of its words, when it is the menu of a small control.
    pub size: Option<f32>,
    /// The lines that carry a symbol, each with its SF Symbol.
    pub symbols: Vec<(String, &'static str)>,
}

impl gpui_kit::Global for Asked {}

#[cfg(target_os = "macos")]
mod mac {
    use super::Entry;
    use gpui_kit::{Action, App, Pixels, Point, Window};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject};
    use objc2::{AnyThread as _, DefinedClass as _, MainThreadMarker, class, define_class, msg_send, sel};
    use objc2_app_kit::NSImage;
    use objc2_foundation::{NSPoint, NSRect, NSString};
    use std::cell::Cell;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    define_class!(
        // The object the lines of the menu send their action to: it keeps the tag of the line that was chosen.
        #[unsafe(super(NSObject))]
        #[name = "GpuiLibMenuTarget"]
        #[ivars = Cell<isize>]
        struct Target;

        impl Target {
            #[unsafe(method(linePicked:))]
            fn line_picked(&self, sender: &AnyObject) {
                let tag: isize = unsafe { msg_send![sender, tag] };
                self.ivars().set(tag);
            }
        }
    );

    impl Target {
        fn new() -> Retained<Self> {
            let this = Self::alloc().set_ivars(Cell::new(-1));
            unsafe { msg_send![super(this), init] }
        }
    }

    pub fn show(entries: Vec<Entry>, at: Point<Pixels>, over: Option<usize>, size: Option<f32>, window: &mut Window, cx: &mut App) {
        let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
        let RawWindowHandle::AppKit(kit) = handle.as_raw() else { return };
        let view = kit.ns_view.as_ptr() as usize;
        let of = Window::window_handle(window);
        let had = window.focused(cx);
        // A menu asked for by the right button is the system's context menu, opened by the click itself: AppKit
        // places it beside the pointer, with no line lit (SwiftUI's `.contextMenu`).
        // Only for an application that asked for it (`context_menus_at_click`).
        let click = if over.is_none() && size.is_none() && cx.try_global::<super::AtClick>().is_some() { right_click() } else { None };
        cx.spawn(async move |cx| {
            let action = run(view, &entries, at, over, size, click);
            let _ = cx.update(move |cx| {
                let _ = of.update(cx, move |_, window, cx| {
                    if let Some(action) = action {
                        super::dispatch(action, had, window, cx);
                    }
                    // The window draws again after the system's tracking: it took no event meanwhile.
                    window.refresh();
                });
            });
        })
        .detach();
    }

    /// The event being handled, when it is a press of the right button (`NSEventTypeRightMouseDown` = 3).
    fn right_click() -> Option<Retained<AnyObject>> {
        MainThreadMarker::new()?;
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let event: Option<Retained<AnyObject>> = msg_send![app, currentEvent];
            let event = event?;
            let kind: usize = msg_send![&*event, type];
            (kind == 3).then_some(event)
        }
    }

    fn run(view: usize, entries: &[Entry], at: Point<Pixels>, over: Option<usize>, size: Option<f32>, click: Option<Retained<AnyObject>>) -> Option<Box<dyn Action>> {
        MainThreadMarker::new()?;
        let view = view as *mut AnyObject;
        let target = Target::new();
        let mut actions: Vec<&dyn Action> = Vec::new();
        let mut tops: Vec<Retained<AnyObject>> = Vec::new();
        let menu = build(entries, &target, &mut actions, Some(&mut tops));
        unsafe {
            // The menu of a small control is in the small size of the menu's font (`.controlSize(.small)`).
            if let Some(size) = size {
                let font: *mut AnyObject = msg_send![class!(NSFont), menuFontOfSize: f64::from(size)];
                if !font.is_null() {
                    let _: () = msg_send![&*menu, setFont: font];
                }
            }
            // GPUI's view has its origin at the bottom left; the window's coordinates start at the top.
            let bounds: NSRect = msg_send![view, bounds];
            let place = NSPoint::new(f64::from(f32::from(at.x)), bounds.size.height - f64::from(f32::from(at.y)));
            let item: *const AnyObject = over.and_then(|ix| tops.get(ix)).map_or(std::ptr::null(), |item| &**item as *const AnyObject);
            match click {
                Some(click) => {
                    let _: () = msg_send![class!(NSMenu), popUpContextMenu: &*menu, withEvent: &*click, forView: view];
                }
                None => {
                    let _: bool = msg_send![&*menu, popUpMenuPositioningItem: item, atLocation: place, inView: view];
                }
            }
        }
        let tag = target.ivars().get();
        usize::try_from(tag).ok().and_then(|tag| actions.get(tag)).map(|action| action.boxed_clone())
    }

    /// The line's picture is to be drawn. Since macOS 27 AppKit hides the pictures of a menu's lines in an app built
    /// with that system's SDK unless the line asks for its own (`preferredImageVisibility`,
    /// `NSMenuItemImageVisibilityVisible` = 1); the Swift app, built with the SDK before, shows them all.
    pub fn shown(item: &AnyObject) {
        unsafe {
            let can: bool = msg_send![item, respondsToSelector: sel!(setPreferredImageVisibility:)];
            if can {
                let _: () = msg_send![item, setPreferredImageVisibility: 1isize];
            }
        }
    }

    /// The system's gear beside "Settings…" in the application's menu, as AppKit gives it to the Swift app's line.
    pub fn gear() {
        if MainThreadMarker::new().is_none() {
            return;
        }
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let bar: *mut AnyObject = msg_send![app, mainMenu];
            if bar.is_null() {
                return;
            }
            let count: isize = msg_send![bar, numberOfItems];
            if count == 0 {
                return;
            }
            let first: *mut AnyObject = msg_send![bar, itemAtIndex: 0isize];
            let menu: *mut AnyObject = msg_send![first, submenu];
            if menu.is_null() {
                return;
            }
            let lines: isize = msg_send![menu, numberOfItems];
            for at in 0..lines {
                let item: *mut AnyObject = msg_send![menu, itemAtIndex: at];
                let title: Retained<NSString> = msg_send![item, title];
                if title.to_string() == "Settings…" {
                    if let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str("gear"), None) {
                        let _: () = msg_send![item, setImage: &*image];
                        shown(&*item);
                    }
                }
            }
        }
    }

    /// An `NSMenu` of the lines. A line that can be chosen has a tag: its place in `actions`.
    fn build<'a>(entries: &'a [Entry], target: &Target, actions: &mut Vec<&'a dyn Action>, mut tops: Option<&mut Vec<Retained<AnyObject>>>) -> Retained<AnyObject> {
        unsafe {
            let menu: Retained<AnyObject> = msg_send![class!(NSMenu), new];
            // Every line says itself whether it is on.
            let _: () = msg_send![&*menu, setAutoenablesItems: false];
            for entry in entries {
                let item: Retained<AnyObject> = match entry {
                    Entry::Separator => msg_send![class!(NSMenuItem), separatorItem],
                    Entry::Header(words) => {
                        let words = NSString::from_str(words);
                        let heading: bool = msg_send![class!(NSMenuItem), respondsToSelector: sel!(sectionHeaderWithTitle:)];
                        if heading {
                            msg_send![class!(NSMenuItem), sectionHeaderWithTitle: &*words]
                        } else {
                            let item: Retained<AnyObject> = msg_send![class!(NSMenuItem), new];
                            let _: () = msg_send![&*item, setTitle: &*words];
                            let _: () = msg_send![&*item, setEnabled: false];
                            item
                        }
                    }
                    Entry::Item { label, action, disabled, checked, symbol, subtitle, help } => {
                        let item: Retained<AnyObject> = msg_send![class!(NSMenuItem), new];
                        let _: () = msg_send![&*item, setTitle: &*NSString::from_str(label)];
                        let _: () = msg_send![&*item, setEnabled: !*disabled];
                        if *checked {
                            // `NSControlStateValueOn`.
                            let _: () = msg_send![&*item, setState: 1isize];
                        }
                        if let Some(image) = symbol.and_then(|name| NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)) {
                            let _: () = msg_send![&*item, setImage: &*image];
                            shown(&item);
                        }
                        if let Some(words) = subtitle {
                            let can: bool = msg_send![&*item, respondsToSelector: sel!(setSubtitle:)];
                            if can {
                                let _: () = msg_send![&*item, setSubtitle: &*NSString::from_str(words)];
                            }
                        }
                        if let Some(words) = help {
                            let _: () = msg_send![&*item, setToolTip: &*NSString::from_str(words)];
                        }
                        if !*disabled {
                            let _: () = msg_send![&*item, setTag: actions.len() as isize];
                            actions.push(action.as_ref());
                            let _: () = msg_send![&*item, setTarget: target as *const Target as *const AnyObject];
                            let _: () = msg_send![&*item, setAction: sel!(linePicked:)];
                        }
                        item
                    }
                    Entry::Sub { label, entries } => {
                        let item: Retained<AnyObject> = msg_send![class!(NSMenuItem), new];
                        let inside = build(entries, target, actions, None);
                        let _: () = msg_send![&*item, setTitle: &*NSString::from_str(label)];
                        let _: () = msg_send![&*item, setSubmenu: &*inside];
                        item
                    }
                };
                let _: () = msg_send![&*menu, addItem: &*item];
                if let Some(tops) = tops.as_deref_mut() {
                    tops.push(item);
                }
            }
            menu
        }
    }
}
