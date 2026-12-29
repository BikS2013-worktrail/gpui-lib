//! The window toolbar: a real `NSToolbar` (unified style) on the GPUI window,
//! so the title bar has the toolbar height, the traffic lights sit where they
//! do in a SwiftUI `WindowGroup` window, the window gets the toolbar-window
//! corner radius and the items are the system's own glass buttons.
//!
//! The window's title is hidden: an application draws it in its content.
//! [`TOOLBAR_HEIGHT`] is the space to leave at the top.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::task::{Poll, Waker};

use gpui_kit::{Action, App, SharedString, Window};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSButton, NSImage};
use objc2_foundation::{NSArray, NSString};

use crate::appkit::ns_window;

fn ns_string(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

/// Height of the unified toolbar area at the top of the window content.
pub const TOOLBAR_HEIGHT: f32 = 52.;

/// One button of the toolbar's trailing (`.primaryAction`) group.
pub struct ToolbarItem {
    id: SharedString,
    title: SharedString,
    symbol: Option<SharedString>,
    show_title: bool,
    help: Option<SharedString>,
    action: Box<dyn Action>,
}

impl ToolbarItem {
    /// `id` must be unique in the toolbar. Pressing the item dispatches
    /// `action` on the window (handle it with `cx.on_action` or `.on_action`).
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, action: impl Action) -> Self {
        ToolbarItem { id: id.into(), title: title.into(), symbol: None, show_title: true, help: None, action: Box::new(action) }
    }
    pub fn symbol(mut self, symbol: impl Into<SharedString>) -> Self {
        self.symbol = Some(symbol.into());
        self
    }
    /// `.labelStyle(.iconOnly)` (the toolbar default); `.titleAndIcon` is what `new` gives.
    pub fn icon_only(mut self) -> Self {
        self.show_title = false;
        self
    }
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }
}

#[derive(Default)]
struct Clicks {
    queue: VecDeque<usize>,
    waker: Option<Waker>,
}

struct DelegateIvars {
    identifiers: Vec<Retained<NSString>>,
    titles: Vec<SharedString>,
    symbols: Vec<Option<SharedString>>,
    show_titles: Vec<bool>,
    help: Vec<Option<SharedString>>,
    clicks: Rc<RefCell<Clicks>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GpuiLibToolbarDelegate"]
    #[ivars = DelegateIvars]
    struct ToolbarDelegate;

    impl ToolbarDelegate {
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed(&self, _toolbar: &AnyObject) -> Retained<NSArray<NSString>> {
            self.identifiers()
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default(&self, _toolbar: &AnyObject) -> Retained<NSArray<NSString>> {
            self.identifiers()
        }

        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item(&self, _toolbar: &AnyObject, identifier: &NSString, _inserted: bool) -> Option<Retained<AnyObject>> {
            self.make_item(identifier)
        }

        #[unsafe(method(itemClicked:))]
        fn item_clicked(&self, sender: &AnyObject) {
            let tag: isize = unsafe { msg_send![sender, tag] };
            let mut clicks = self.ivars().clicks.borrow_mut();
            clicks.queue.push_back(tag as usize);
            if let Some(waker) = clicks.waker.take() {
                waker.wake();
            }
        }
    }
);

impl ToolbarDelegate {
fn make_item(&self, identifier: &NSString) -> Option<Retained<AnyObject>> {
        let ivars = self.ivars();
        let index = ivars.identifiers.iter().position(|i| i.isEqualToString(identifier))?;
        let mtm = MainThreadMarker::new()?;
        unsafe {
            let item: Allocated<AnyObject> = msg_send![objc2::class!(NSToolbarItem), alloc];
            let item: Retained<AnyObject> = msg_send![item, initWithItemIdentifier: identifier];
            let title = ns_string(&ivars.titles[index]);
            let _: () = msg_send![&*item, setLabel: &*title];
            let image = ivars.symbols[index]
                .as_ref()
                .and_then(|name| NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns_string(name), None));
            if ivars.show_titles[index] {
                // Title and icon inside one toolbar button, as SwiftUI's
                // `.labelStyle(.titleAndIcon)` gives.
                let button = NSButton::new(mtm);
                button.setTitle(&title);
                let _: () = msg_send![&*button, setBezelStyle: 11isize]; // NSBezelStyleToolbar
                if let Some(image) = &image {
                    button.setImage(Some(image));
                    let _: () = msg_send![&*button, setImagePosition: 2isize]; // NSImageLeft
                }
                button.setTag(index as isize);
                button.setTarget(Some(self));
                button.setAction(Some(sel!(itemClicked:)));
                let _: () = msg_send![&*item, setView: &*button];
            } else {
                if let Some(image) = &image {
                    let _: () = msg_send![&*item, setImage: &**image];
                }
                let _: () = msg_send![&*item, setBordered: true];
                let _: () = msg_send![&*item, setTag: index as isize];
                let _: () = msg_send![&*item, setTarget: self];
                let _: () = msg_send![&*item, setAction: sel!(itemClicked:)];
            }
            if let Some(help) = &ivars.help[index] {
                let _: () = msg_send![&*item, setToolTip: &*ns_string(help)];
            }
            Some(item)
        }
    }

    fn identifiers(&self) -> Retained<NSArray<NSString>> {
        let mut all: Vec<Retained<NSString>> = vec![NSString::from_str("NSToolbarFlexibleSpaceItem")];
        all.extend(self.ivars().identifiers.iter().cloned());
        NSArray::from_retained_slice(&all)
    }
}

/// Installs a unified `NSToolbar` with `items` at the trailing edge on the
/// window. Call it once from the window's build closure. The window must have
/// its content under a transparent title bar.
///
/// ```ignore
/// install_toolbar(window, cx, vec![ToolbarItem::new("settings", "Settings", OpenSettings).symbol("gearshape").help("Open Settings")]);
/// ```
pub fn install_toolbar(window: &mut Window, cx: &mut App, items: Vec<ToolbarItem>) {
    let Some(ns_window) = ns_window(window) else { return };
    let Some(mtm) = MainThreadMarker::new() else { return };
    let clicks = Rc::new(RefCell::new(Clicks::default()));
    let mut actions = Vec::new();
    let mut ivars = DelegateIvars {
        identifiers: Vec::new(),
        titles: Vec::new(),
        symbols: Vec::new(),
        show_titles: Vec::new(),
        help: Vec::new(),
        clicks: clicks.clone(),
    };
    for item in items {
        ivars.identifiers.push(ns_string(&format!("gpui-lib.{}", item.id)));
        ivars.titles.push(item.title);
        ivars.symbols.push(item.symbol);
        ivars.show_titles.push(item.show_title);
        ivars.help.push(item.help);
        actions.push(item.action);
    }
    let delegate: Retained<ToolbarDelegate> = {
        let this = ToolbarDelegate::alloc(mtm).set_ivars(ivars);
        unsafe { msg_send![super(this), init] }
    };
    unsafe {
        let toolbar: Allocated<AnyObject> = msg_send![objc2::class!(NSToolbar), alloc];
        let toolbar: Retained<AnyObject> = msg_send![toolbar, initWithIdentifier: &*ns_string("gpui-lib.toolbar")];
        let _: () = msg_send![&*toolbar, setDelegate: &*delegate];
        let _: () = msg_send![&*toolbar, setDisplayMode: 2isize]; // icon only
        let _: () = msg_send![&*toolbar, setAllowsUserCustomization: false];
        let _: () = msg_send![&*ns_window, setTitleVisibility: 1isize]; // hidden: GPUI draws the title
        let _: () = msg_send![&*ns_window, setToolbar: &*toolbar];
        let _: () = msg_send![&*ns_window, setToolbarStyle: 3isize]; // unified
    }
    // The delegate is not retained by the toolbar: the task below keeps it
    // alive for as long as the window exists and delivers the clicks.
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let _delegate = delegate;
        loop {
            let index = std::future::poll_fn(|context| {
                let mut clicks = clicks.borrow_mut();
                match clicks.queue.pop_front() {
                    Some(index) => Poll::Ready(index),
                    None => {
                        clicks.waker = Some(context.waker().clone());
                        Poll::Pending
                    }
                }
            })
            .await;
            let Some(action) = actions.get(index).map(|a| a.boxed_clone()) else { continue };
            let alive = cx.update(|cx| handle.update(cx, |_, window, cx| window.dispatch_action(action, cx)).is_ok());
            if !alive {
                break;
            }
        }
    })
    .detach();
}
