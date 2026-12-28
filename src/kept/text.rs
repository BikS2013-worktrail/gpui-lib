//! Selectable text as a real AppKit view inside GPUI content: `Text(…).textSelection(.enabled)`.
//!
//! A wrapping, selectable `NSTextField` label, put in the window through GPUI's `NativeView`. macOS only. The
//! selection, its colours, copying, the menu of the right button, Look Up and the services are the
//! system's.
//!
//! * A **host view** ([`ControlHost`]) is filled with the colour of the GPUI surface under the label
//!   (GPUI shows a native view through a hole in its own content), and forwards first responder to
//!   the label (GPUI makes the attached view first responder; the label is its child).
//! * The label is laid out by its alignment rectangle (`alignmentRectInsets`), as SwiftUI does.
//! * Its frame follows its GPUI element with a delay of up to two frames while scrolling or
//!   resizing; the host shows the surface's colour meanwhile.

use std::cell::{Cell, RefCell};

use gpui_kit::{App, NativeView, ParentElement, Rgba, Styled, Window, div, px};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{NSAutoresizingMaskOptions, NSColor, NSEvent, NSFont, NSRectFill, NSTextField, NSView};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::{FocusNextControl, FocusPrevControl};
use crate::appkit::native_view;

/// What to do with the scroll wheel over the label: the distance to scroll by, in points.
type WheelHandler = Box<dyn Fn(f32)>;

pub struct ControlHostIvars {
    control: RefCell<Option<Retained<NSView>>>,
    fill: RefCell<Option<Retained<NSColor>>>,
    wheel: RefCell<Option<WheelHandler>>,
}

define_class!(
    /// The view GPUI embeds: filled with the backing colour, the label inside it.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "GpuiLibTextHost"]
    #[ivars = ControlHostIvars]
    pub struct ControlHost;

    impl ControlHost {
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, dirty: NSRect) {
            if let Some(fill) = self.ivars().fill.borrow().as_ref() {
                fill.setFill();
                NSRectFill(dirty);
            }
        }

        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            // A translucent backing (a tinted box on the window's own background) is not opaque.
            self.ivars().fill.borrow().as_ref().is_some_and(|fill| fill.alphaComponent() >= 1.0)
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            self.ivars().control.borrow().as_ref().is_some_and(|control| control.acceptsFirstResponder())
        }

        /// GPUI gives the keyboard to the view it attached, which is this host. The control is
        /// what must have it (AppKit sets the window's first responder before it calls this, so
        /// the nested request wins, as it does when an `NSTextField` hands over to its field editor).
        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            let control = self.ivars().control.borrow().clone();
            // A field that still has its field editor is being asked in the middle of AppKit's
            // `endEditingFor:` (GPUI puts first responder back at once when AppKit takes it off a
            // focused view). Accepting starts a new editing session inside the end of the old one,
            // and AppKit recurses without end (seen with Return, and it holds for a field that is
            // disabled while it is edited). Declining leaves the keyboard with the GPUI view.
            let is_ending = control
                .as_ref()
                .and_then(|control| control.downcast_ref::<NSTextField>())
                .is_some_and(|field| field.currentEditor().is_some());
            match (control, self.window()) {
                (Some(control), Some(window)) if !is_ending => window.makeFirstResponder(Some(&control)),
                _ => false,
            }
        }

        /// A control that does not scroll passes the wheel up to its superviews, and GPUI is not
        /// told of a wheel over a native view: the surface that scrolls gets it from here.
        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            match self.ivars().wheel.borrow().as_ref() {
                Some(wheel) => {
                    let delta = event.scrollingDeltaY() as f32;
                    // A wheel with notches reports lines; GPUI scrolls its line height (20) for one.
                    wheel(if event.hasPreciseScrollingDeltas() { delta } else { delta * 20.0 });
                }
                None => {
                    let _: () = unsafe { msg_send![super(self), scrollWheel: event] };
                }
            }
        }
    }
);

impl ControlHost {
    fn new(control: &NSView, frame: NSSize, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ControlHostIvars {
            control: RefCell::new(None),
            fill: RefCell::new(None),
            wheel: RefCell::new(None),
        });
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), frame);
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: rect] };
        control.setFrame(rect);
        control.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
        this.addSubview(control);
        *this.ivars().control.borrow_mut() = Some(control.retain());
        this
    }

    /// The colour of the GPUI surface under the control (a fixed sRGB value, as GPUI draws it).
    pub fn set_fill(&self, color: Rgba) {
        let fill = NSColor::colorWithSRGBRed_green_blue_alpha(color.r as f64, color.g as f64, color.b as f64, color.a as f64);
        *self.ivars().fill.borrow_mut() = Some(fill);
        self.setNeedsDisplay(true);
    }
}

/// Edge insets in points, AppKit's meaning (the frame is larger than the alignment rectangle by
/// these amounts).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
}

/// A live label in a GPUI window.
///
/// Keep it in the view's state for as long as the text is shown; `element()` is what the view
/// returns from `render`. Dropping it removes the label from the window.
pub struct NativeText {
    /// The AppKit label, for anything this module does not wrap.
    pub control: Retained<NSTextField>,
    host: Retained<ControlHost>,
    view: NativeView,
    frame: Cell<(f32, f32)>,
    fill: Cell<Option<Rgba>>,
}

impl NativeText {
    /// `alignmentRectInsets` of the label.
    pub fn insets(&self) -> Insets {
        let insets = self.control.alignmentRectInsets();
        Insets { top: insets.top as f32, left: insets.left as f32, bottom: insets.bottom as f32, right: insets.right as f32 }
    }

    /// Fixes the size of its frame, in points.
    pub fn set_frame_size(&self, width: f32, height: f32) {
        self.frame.set((width, height));
    }

    /// Changes the text (nothing when it is the same, so that the selection stays).
    pub fn set_text(&self, text: &str) {
        if self.control.stringValue().to_string() != text {
            self.control.setStringValue(&NSString::from_str(text));
        }
    }

    /// The wheel over the label scrolls the surface it stands on: `wheel` gets the distance in
    /// points. It runs inside AppKit's event, with GPUI possibly in use: it may only pass the
    /// distance on (to a channel).
    pub fn set_on_wheel(&self, wheel: impl Fn(f32) + 'static) {
        *self.host.ivars().wheel.borrow_mut() = Some(Box::new(wheel));
    }

    /// The colour of the GPUI surface the label stands on. Call from `render` (it does nothing when
    /// the colour is unchanged), so that an appearance change reaches the host.
    pub fn set_backing(&self, color: Rgba, cx: &mut App) {
        if self.fill.replace(Some(color)) != Some(color) {
            self.host.set_fill(color);
            // Also what the window shows for the frame or two in which the view lags its element.
            self.view.set_background(color, cx);
        }
    }

    /// Whether the label is the window's first responder (itself or its field editor).
    pub fn is_first_responder(&self) -> bool {
        let Some(window) = self.control.window() else { return false };
        let Some(responder) = window.firstResponder() else { return false };
        let responder: &AnyObject = &responder;
        let is_view: bool = unsafe { msg_send![responder, isKindOfClass: objc2::class!(NSView)] };
        is_view && unsafe { msg_send![responder, isDescendantOf: &*self.host] }
    }

    /// The element: a box of the layout size with the label's frame placed around it.
    pub fn element(&self) -> gpui_kit::Div {
        let (width, height) = self.frame.get();
        let insets = self.insets();
        div().relative().flex_none().w(px(width - insets.left - insets.right)).h(px(height - insets.top - insets.bottom)).child(
            div().absolute().left(px(-insets.left)).top(px(-insets.top)).w(px(width)).h(px(height)).child(self.view.clone()),
        )
    }
}

/// `Text(text).textSelection(.enabled)` on several lines: a wrapping `NSTextField` label that can
/// be selected and copied, `width` points wide and as tall as its text.
pub fn native_selectable_text(
    text: &str,
    font: &NSFont,
    color: Rgba,
    width: f32,
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::Result<NativeText> {
    let mtm = MainThreadMarker::new().expect("main thread");
    let field = NSTextField::wrappingLabelWithString(&NSString::from_str(text), mtm);
    field.setFont(Some(font));
    field.setSelectable(true);
    field.setTextColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(
        color.r as f64,
        color.g as f64,
        color.b as f64,
        color.a as f64,
    )));
    // Measured against SwiftUI's text of the same words and width: the label draws its lines from
    // its frame's left edge, breaks them at the same places and draws the same glyphs.
    field.setPreferredMaxLayoutWidth(width as f64);
    let height = field
        .cell()
        .map(|cell| cell.cellSizeForBounds(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width as f64, 1.0e6))).height)
        .unwrap_or(16.0);
    let host = ControlHost::new(&field, NSSize::new(width as f64, height), mtm);
    let view = native_view(&host, window, cx)?;
    view.reserve_action::<FocusNextControl>();
    view.reserve_action::<FocusPrevControl>();
    Ok(NativeText { control: field, host, view, frame: Cell::new((width, height as f32)), fill: Cell::new(None) })
}
