//! SwiftUI's `ScrollView` with the scroller AppKit prefers
//! (`NSScroller.preferredScrollerStyle`).
//!
//! With the legacy style (a mouse is connected, or "Show scroll bars:
//! Always") a vertical scroller that is needed takes 17 pt from the
//! content's width and is always drawn: a rounded track, 11 pt wide, 3 pt
//! from the trailing edge and the top, with the knob inside. With the
//! overlay style the content keeps the whole width and the scroller is
//! the kit's own.
//!
//! ```ignore
//! struct Panel { scroll: ScrollArea }
//! // in render:
//! self.scroll.view("cut-scroll", content, cx)
//! ```

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{
    App, Bounds, Div, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, ScrollHandle,
    Styled, canvas, div, point, prelude::*, px,
};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::theme::ActiveTheme as _;

/// `NSScroller.preferredScrollerStyle == .legacy`.
pub fn prefers_legacy_scrollers() -> bool {
    crate::symbols::legacy_scrollers()
}

/// When the process first asked for a scroll view.
fn started() -> std::time::Instant {
    static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    *STARTED.get_or_init(std::time::Instant::now)
}

/// What the legacy scroller takes from the content's width.
pub const LEGACY_SCROLLER_WIDTH: f32 = 17.;
const TRACK_WIDTH: f32 = 11.;
const TRACK_INSET: f32 = 3.;
/// The track ends above the window's rounded corner.
const TRACK_BOTTOM_INSET: f32 = 10.5;
const KNOB_MIN_LENGTH: f32 = 20.;

/// The scroll position and the scroller of one `ScrollView`.
#[derive(Clone)]
pub struct ScrollArea {
    handle: ScrollHandle,
    /// The scroller had its place in the last frame.
    reserved: Rc<Cell<bool>>,
    /// Frames in a row in which the scroller came or went (a content that
    /// fits only without the scroller keeps it).
    flips: Rc<Cell<u8>>,
    /// While the knob is dragged: the pointer's y and the offset at the start.
    drag: Rc<Cell<Option<(Pixels, Pixels)>>>,
    /// The view's width as the last render knew it.
    seen_width: Rc<Cell<f32>>,
    /// The style, where it is not AppKit's (tests).
    legacy: Option<bool>,
    /// The scroller takes its width from the content (`ScrollView`); a
    /// grouped `Form` keeps the width and has the scroller over its margin.
    takes_width: bool,
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollArea {
    pub fn new() -> Self {
        Self::make(None)
    }

    pub fn with_style(legacy: bool) -> Self {
        Self::make(Some(legacy))
    }

    /// The scroll view of a grouped `Form`.
    pub fn form() -> Self {
        ScrollArea { takes_width: false, ..Self::make(None) }
    }

    fn make(legacy: Option<bool>) -> Self {
        ScrollArea {
            handle: ScrollHandle::new(),
            reserved: Rc::new(Cell::new(false)),
            flips: Rc::new(Cell::new(0)),
            drag: Rc::new(Cell::new(None)),
            seen_width: Rc::new(Cell::new(0.)),
            legacy,
            takes_width: true,
        }
    }

    pub fn handle(&self) -> &ScrollHandle {
        &self.handle
    }

    /// The width the content had in the last layout (0 before the first).
    pub fn content_width(&self) -> f32 {
        let width = f32::from(self.handle.bounds().size.width);
        if self.reserved.get() && self.takes_width { (width - LEGACY_SCROLLER_WIDTH).max(0.) } else { width }
    }

    /// `proxy.scrollTo(last, anchor: .bottom)`.
    pub fn scroll_to_bottom(&self) {
        self.handle.scroll_to_bottom();
    }

    /// The knob's length and its distance from the track's start, for a
    /// view `visible` high over a content `visible + overflow` high,
    /// scrolled by `scrolled`, in a track `track` long.
    pub fn knob(visible: f32, overflow: f32, scrolled: f32, track: f32) -> (f32, f32) {
        let length = (track * visible / (visible + overflow)).max(KNOB_MIN_LENGTH).min(track);
        let travel = track - length;
        let position = if overflow > 0. { travel * (scrolled / overflow).clamp(0., 1.) } else { 0. };
        (length, position)
    }

    /// `ScrollView { content }` filling its place.
    pub fn view(&self, id: &'static str, content: impl IntoElement, cx: &App) -> Div {
        // Whoever lays its content out for the width (`content_width`)
        // is rendered again when the width turns out to be another.
        self.seen_width.set(f32::from(self.handle.bounds().size.width));
        let (handle, seen) = (self.handle.clone(), self.seen_width.clone());
        self.view_inner(id, content, cx).child(
            canvas(
                |_, _, _| (),
                move |_, _, window, _| {
                    if (f32::from(handle.bounds().size.width) - seen.get()).abs() > 0.25 {
                        window.refresh();
                    }
                },
            )
            .absolute()
            .size_0(),
        )
    }

    fn view_inner(&self, id: &'static str, content: impl IntoElement, cx: &App) -> Div {
        let scrolling =
            |gutter: f32| div().id(id).size_full().track_scroll(&self.handle).overflow_y_scroll().pr(px(gutter)).child(content);
        let legacy = self.legacy.unwrap_or_else(prefers_legacy_scrollers);
        if !legacy {
            let mut area = div().relative().size_full().child(scrolling(0.)).child(Scrollbar::vertical(&self.handle));
            // AppKit learns that a mouse is connected (and with it the
            // legacy style) a moment after the app starts.
            if self.legacy.is_none() && started().elapsed() < std::time::Duration::from_secs(4) {
                area = area.child(
                    canvas(|_, _, _| (), |_, _, window, _| window.on_next_frame(|window, _| window.refresh()))
                        .absolute()
                        .size_0(),
                );
            }
            return area;
        }
        // What the last layout says: the scroller is there when the content
        // is higher than the view.
        let overflow = self.handle.max_offset().y;
        let needed = overflow > px(0.5);
        let was = self.reserved.get();
        let reserved = if needed == was {
            self.flips.set(0);
            was
        } else if self.flips.get() >= 2 {
            true
        } else {
            self.flips.set(self.flips.get() + 1);
            needed
        };
        self.reserved.set(reserved);
        let mut area = div().relative().size_full().child(scrolling(if reserved && self.takes_width { LEGACY_SCROLLER_WIDTH } else { 0. }));
        if reserved != was || !reserved {
            // The next layout tells whether the scroller is (still) needed.
            let (handle, reserved_now) = (self.handle.clone(), reserved);
            area = area.child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        if (handle.max_offset().y > px(0.5)) != reserved_now {
                            window.refresh();
                        }
                    },
                )
                .absolute()
                .size_0(),
            );
        }
        if !reserved {
            return area;
        }
        // Measured on SwiftUI: 243 and 122 on white, 45 and 160 on the dark window.
        let (track_color, knob_color) = if cx.theme().is_dark() {
            (gpui_kit::rgba(0xffffff0c), gpui_kit::rgba(0xffffff91))
        } else {
            (gpui_kit::rgba(0x0000000c), gpui_kit::rgba(0x00000085))
        };
        let visible = f32::from(self.handle.bounds().size.height);
        let track = (visible - TRACK_INSET - TRACK_BOTTOM_INSET).max(0.);
        let scrolled = -f32::from(self.handle.offset().y);
        let (length, position) = Self::knob(visible, f32::from(overflow), scrolled, track);
        let travel = track - length;
        let (handle, drag) = (self.handle.clone(), self.drag.clone());
        let (press_handle, press_drag) = (self.handle.clone(), self.drag.clone());
        let page_handle = self.handle.clone();
        area.child(
            div()
                .id((id, 1usize))
                .absolute()
                .top(px(TRACK_INSET))
                .right(px(TRACK_INSET))
                .w(px(TRACK_WIDTH))
                .h(px(track))
                .rounded(px(TRACK_WIDTH / 2.))
                .bg(track_color)
                // A click in the track: one page toward it.
                .on_mouse_down(MouseButton::Left, move |event, window, _| {
                    let bounds = page_handle.bounds();
                    let y = f32::from(event.position.y - bounds.origin.y) - TRACK_INSET;
                    let page = f32::from(bounds.size.height);
                    let offset = page_handle.offset();
                    let to = if y < position { scrolled - page } else { scrolled + page };
                    let to = to.clamp(0., f32::from(page_handle.max_offset().y));
                    page_handle.set_offset(point(offset.x, px(-to)));
                    window.refresh();
                })
                .child(
                    div()
                        .id((id, 2usize))
                        .absolute()
                        .top(px(position))
                        .left_0()
                        .w(px(TRACK_WIDTH))
                        .h(px(length))
                        .rounded(px(TRACK_WIDTH / 2.))
                        .bg(knob_color)
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            press_drag.set(Some((event.position.y, press_handle.offset().y)));
                            cx.stop_propagation();
                        }),
                )
                .child(
                    canvas(
                        |_, _, _| (),
                        move |_: Bounds<Pixels>, _, window, _| {
                            let (move_handle, move_drag) = (handle.clone(), drag.clone());
                            window.on_mouse_event(move |event: &MouseMoveEvent, _, window, _| {
                                let Some((start_y, start_offset)) = move_drag.get() else { return };
                                if travel <= 0. {
                                    return;
                                }
                                let overflow = f32::from(move_handle.max_offset().y);
                                let moved = f32::from(event.position.y - start_y) * overflow / travel;
                                let to = (-f32::from(start_offset) + moved).clamp(0., overflow);
                                move_handle.set_offset(point(move_handle.offset().x, px(-to)));
                                window.refresh();
                            });
                            let up_drag = drag.clone();
                            window.on_mouse_event(move |_: &MouseUpEvent, _, _, _| up_drag.set(None));
                        },
                    )
                    .absolute()
                    .size_0(),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knob_shows_the_visible_share() {
        // As measured on SwiftUI: a 387 pt view over 700 pt of content.
        let (length, position) = ScrollArea::knob(387., 313., 0., 373.5);
        assert!((length - 206.5).abs() < 0.5, "{length}");
        assert_eq!(position, 0.);
        let (length, position) = ScrollArea::knob(387., 313., 313., 373.5);
        assert!((length + position - 373.5).abs() < 0.001);
        // Never shorter than the minimum, never outside the track.
        assert_eq!(ScrollArea::knob(100., 100_000., 50_000., 90.).0, 20.);
        assert_eq!(ScrollArea::knob(100., 0., 0., 90.), (90., 0.));
    }
}
