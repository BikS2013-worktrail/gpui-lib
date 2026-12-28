//! A real `NSPopover` whose content is a GPUI window: under an item of the menu bar, or on a window. macOS only.
//!
//! The popover gives the arrow, the system's material and border, the opening and closing animation,
//! transient closing (a click outside, Escape through `performClose`), and placement on the screen.
//! Its content view is empty; a borderless transparent GPUI window is made a CHILD window of the
//! popover's window and kept over the content rectangle. GPUI's view cannot be moved into the popover
//! itself: GPUI ties its renderer, input and resize handling to the `NSWindow` it created.

use std::cell::RefCell;

use gpui_kit::{
    AnyWindowHandle, App, Bounds, Entity, Pixels, Render, Size, Task, Window, WindowBackgroundAppearance, WindowBounds,
    WindowKind, WindowOptions, point, px,
};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameVibrantDark, NSAppearanceNameVibrantLight,
    NSAutoresizingMaskOptions, NSBox, NSBoxType, NSColor, NSPopover, NSPopoverBehavior, NSPopoverDelegate, NSTitlePosition, NSView,
    NSViewController, NSWindow, NSWindowOrderingMode,
};
use objc2_foundation::{NSNotification, NSPoint, NSRect, NSRectEdge, NSSize};

use crate::appkit::{never_key_with_key_look, ns_window, open_clear_window, view_rect};

struct DelegateIvars {
    content: RefCell<Option<Retained<NSWindow>>>,
    on_close: RefCell<Option<Box<dyn Fn()>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GpuiLibPopoverDelegate"]
    #[ivars = DelegateIvars]
    struct PopoverDelegate;

    unsafe impl NSObjectProtocol for PopoverDelegate {}

    unsafe impl NSPopoverDelegate for PopoverDelegate {
        #[unsafe(method(popoverWillClose:))]
        fn popover_will_close(&self, _notification: &NSNotification) {
            // The child goes with its parent's animation only if it leaves first.
            if let Some(content) = self.ivars().content.borrow().as_ref() {
                if let Some(parent) = content.parentWindow() {
                    parent.removeChildWindow(content);
                }
                content.orderOut(None);
            }
        }

        #[unsafe(method(popoverDidClose:))]
        fn popover_did_close(&self, _notification: &NSNotification) {
            if let Some(on_close) = self.ivars().on_close.borrow().as_ref() {
                on_close();
            }
        }
    }
);

/// The ground of the popover. In the look of macOS 26 a popover is clear glass: what is behind it
/// shows through so much that a text of one colour cannot be read over it everywhere (AppKit's own
/// labels change with the glass, drawn ones cannot). The window colour, following the popover's
/// appearance, covers `veil` of it (0: the glass alone, 1: nothing shows through); the glass keeps its
/// edge and a hint of what is behind.
fn ground(bounds: NSRect, veil: f64, mtm: MainThreadMarker) -> Retained<NSBox> {
    /// Further than the arrow reaches: the popover cuts it to its own shape.
    const BEYOND: f64 = 30.0;
    let frame = NSRect::new(
        NSPoint::new(-BEYOND, -BEYOND),
        NSSize::new(bounds.size.width + 2.0 * BEYOND, bounds.size.height + 2.0 * BEYOND),
    );
    let ground = NSBox::initWithFrame(NSBox::alloc(mtm), frame);
    ground.setBoxType(NSBoxType::Custom);
    ground.setTitlePosition(NSTitlePosition::NoTitle);
    ground.setBorderWidth(0.0);
    ground.setFillColor(&NSColor::windowBackgroundColor());
    ground.setAlphaValue(veil);
    ground.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
    ground
}

/// An `NSPopover` with GPUI content. Keep it for the life of what it stands on.
pub struct Popover {
    pub popover: Retained<NSPopover>,
    /// The GPUI window that draws the content.
    pub window: AnyWindowHandle,
    content: Retained<NSWindow>,
    delegate: Retained<PopoverDelegate>,
}

impl Popover {
    /// Makes the popover and its (hidden) GPUI content window of `size` points. `veil`: how much of
    /// the window colour covers the popover's glass, 0 to 1. `on_close` runs after the popover
    /// closed, however it was closed.
    pub fn new<V: Render>(
        size: Size<Pixels>,
        veil: f64,
        cx: &mut App,
        on_close: impl Fn() + 'static,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Task<gpui_kit::Result<Popover>> {
        let options = WindowOptions {
            titlebar: None,
            show: false,
            focus: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.0), px(0.0)), size))),
            ..Default::default()
        };
        let opened = open_clear_window(options, cx, build);
        cx.spawn(async move |cx| {
            let (handle, _) = opened.await?;
            let content = cx
                .update(|cx| handle.update(cx, |_, window, _| ns_window(window)))?
                .ok_or_else(|| std::io::Error::other("the popover content has no NSWindow"))?;
            let mtm = MainThreadMarker::new().ok_or_else(|| std::io::Error::other("not on the main thread"))?;
            content.setHasShadow(false);
            let popover = NSPopover::new(mtm);
            popover.setBehavior(NSPopoverBehavior::Transient);
            popover.setAnimates(true);
            let controller = NSViewController::new(mtm);
            let (width, height) = (f32::from(size.width) as f64, f32::from(size.height) as f64);
            let view = NSView::initWithFrame(NSView::alloc(mtm), NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height)));
            view.addSubview(&ground(view.bounds(), veil, mtm));
            controller.setView(&view);
            popover.setContentViewController(Some(&controller));
            popover.setContentSize(NSSize::new(width, height));
            let delegate = PopoverDelegate::alloc(mtm).set_ivars(DelegateIvars {
                content: RefCell::new(Some(content.clone())),
                on_close: RefCell::new(Some(Box::new(on_close))),
            });
            let delegate: Retained<PopoverDelegate> = unsafe { msg_send![super(delegate), init] };
            popover.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*delegate)));
            Ok(Popover { popover, window: handle, content, delegate })
        })
    }

    pub fn is_shown(&self) -> bool {
        self.popover.isShown()
    }

    /// `popover.show(relativeTo: view.bounds, of: view, preferredEdge: .minY)` and the content
    /// window over it, key.
    pub fn show(&self, relative_to: &NSView) {
        self.popover.showRelativeToRect_ofView_preferredEdge(relative_to.bounds(), relative_to, NSRectEdge::MinY);
        self.place_content();
    }

    /// For a popover on a window (SwiftUI's `.popover`) whose content takes no typed text: the
    /// popover's own window gets the keyboard, so the window it belongs to keeps its active look,
    /// and the controls of the content look as on the popover's material.
    pub fn keep_keyboard_in_popover(&self, dark: bool) {
        never_key_with_key_look(&self.content);
        let name = unsafe { if dark { NSAppearanceNameVibrantDark } else { NSAppearanceNameVibrantLight } };
        self.content.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
    }

    /// SwiftUI's `.popover(isPresented:arrowEdge: .bottom)`: below `bounds` (GPUI window
    /// coordinates) of the window whose content view is `view`, with its arrow at the middle.
    pub fn show_below(&self, view: &NSView, bounds: gpui_kit::Bounds<gpui_kit::Pixels>) {
        let below = if view.isFlipped() { NSRectEdge::MaxY } else { NSRectEdge::MinY };
        self.popover.showRelativeToRect_ofView_preferredEdge(view_rect(view, bounds), view, below);
        self.place_content();
    }

    /// Puts the content window over the popover's content rectangle (call again after
    /// `set_content_size`).
    pub fn place_content(&self) {
        let Some(controller) = self.popover.contentViewController() else { return };
        let view = controller.view();
        let Some(popover_window) = view.window() else { return };
        let in_window = view.convertRect_toView(view.bounds(), None);
        let on_screen = popover_window.convertRectToScreen(in_window);
        self.content.setFrame_display(on_screen, true);
        if self.content.parentWindow().is_none() {
            unsafe { popover_window.addChildWindow_ordered(&self.content, NSWindowOrderingMode::Above) };
        }
        if self.content.canBecomeKeyWindow() {
            self.content.makeKeyAndOrderFront(None);
        } else {
            self.content.orderFront(None);
            popover_window.makeKeyWindow();
        }
    }

    /// `popover.contentSize = …` (a SwiftUI popover follows its content's size).
    pub fn set_content_size(&self, size: Size<Pixels>) {
        self.popover.setContentSize(NSSize::new(f32::from(size.width) as f64, f32::from(size.height) as f64));
        if self.is_shown() {
            self.place_content();
        }
    }

    /// `popover.performClose(nil)`.
    ///
    /// Measured: with the GPUI child window attached and key, `performClose` alone leaves the
    /// popover open (`isShown` stays true, the delegate is not told). The child is detached first;
    /// if AppKit still declines, `close()` is used, which cannot be declined.
    pub fn close(&self) {
        if let Some(parent) = self.content.parentWindow() {
            parent.removeChildWindow(&self.content);
        }
        self.content.orderOut(None);
        unsafe { self.popover.performClose(None) };
        if self.popover.isShown() {
            self.popover.close();
        }
    }

    /// The delegate object (kept alive here).
    pub fn delegate(&self) -> &NSObject {
        &self.delegate
    }
}
