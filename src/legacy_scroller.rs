//! The scroller of a `ScrollView` while the system shows scroll bars all
//! the time (System Settings ▸ Appearance ▸ Show scroll bars: Always, or
//! "Automatically" with a mouse connected): a gutter beside the content
//! with a rounded track and knob. `long_list` draws the overlay
//! scroller only, and SwiftUI narrows the content by the gutter in this
//! style — which moves every line break of a transcript.
//!
//! Use [`legacy_scrollers_preferred`] to choose, give the list the pane's
//! width less [`GUTTER_WIDTH`], and put [`legacy_scroller`] in the gutter.
//!
//! Measures and colours are those of a SwiftUI list on
//! macOS 26 (2x): gutter 17 pt; track and knob 11 pt wide, 3 pt from the
//! sides, the top and the bottom.

use gpui_kit::{
    App, Bounds, DispatchPhase, Hitbox, HitboxBehavior, Hsla, IntoElement, ListState, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Styled, Window, canvas, point, px, size,
};
use gpui_kit::component::theme::ActiveTheme as _;

pub const GUTTER_WIDTH: f32 = 17.;
const TRACK_WIDTH: f32 = 11.;
const TRACK_SIDE_INSET: f32 = 3.;
const TRACK_TOP_INSET: f32 = 3.;
const TRACK_BOTTOM_INSET: f32 = 3.;
const KNOB_MIN_LENGTH: f32 = 22.;

/// `NSScroller.preferredScrollerStyle == .legacy`.
pub fn legacy_scrollers_preferred() -> bool {
    crate::symbols::legacy_scrollers()
}

/// Where the knob is: its offset along the track and its length, for a
/// track `track` long over a viewport `viewport` high showing content
/// scrolled by `offset` of at most `max_offset`. `None` when everything fits.
pub fn knob(track: f32, viewport: f32, offset: f32, max_offset: f32) -> Option<(f32, f32)> {
    if !(max_offset > 0.) || !(track > 0.) || !(viewport > 0.) {
        return None;
    }
    let content = viewport + max_offset;
    let length = (track * viewport / content).max(KNOB_MIN_LENGTH).min(track);
    let position = (offset / max_offset).clamp(0., 1.) * (track - length);
    Some((position, length))
}

/// The content offset that puts the knob `position` along the track.
pub fn offset_for_knob(position: f32, length: f32, track: f32, max_offset: f32) -> f32 {
    if track <= length {
        return 0.;
    }
    (position / (track - length)).clamp(0., 1.) * max_offset
}

fn colors(cx: &App) -> (Hsla, Hsla) {
    // (track, knob), measured: #f3f3f3 and #7a7a7a on white in light,
    // 48 and 162 on a background of 38 in dark.
    if cx.theme().is_dark() {
        (gpui_kit::rgba(0xffffff0c).into(), gpui_kit::rgba(0xffffff92).into())
    } else {
        (gpui_kit::rgba(0x0000000c).into(), gpui_kit::rgba(0x00000085).into())
    }
}

/// Where in the knob the pointer holds it while it is dragged; keep one per
/// scroller in the view.
pub type ScrollerGrab = std::rc::Rc<std::cell::Cell<Option<f32>>>;

/// The scroller of `list`, filling a gutter [`GUTTER_WIDTH`] wide: drag
/// the knob, or click the track to move by a page.
pub fn legacy_scroller(list: &ListState, grab: &ScrollerGrab) -> impl IntoElement + use<> {
    let list = list.clone();
    let grab = grab.clone();
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds: Bounds<Pixels>, hitbox: Hitbox, window: &mut Window, cx: &mut App| {
            let grab = grab.clone();
            let track = Bounds::new(
                point(bounds.left() + px(TRACK_SIDE_INSET), bounds.top() + px(TRACK_TOP_INSET)),
                size(px(TRACK_WIDTH), bounds.size.height - px(TRACK_TOP_INSET + TRACK_BOTTOM_INSET)),
            );
            let track_length = f32::from(track.size.height);
            let viewport = f32::from(list.viewport_bounds().size.height);
            let max_offset = f32::from(list.max_offset_for_scrollbar().y);
            let offset = -f32::from(list.scroll_px_offset_for_scrollbar().y);
            let Some((position, length)) = knob(track_length, viewport, offset, max_offset) else { return };
            let (track_color, knob_color) = colors(cx);
            let radius = px(TRACK_WIDTH / 2.);
            let fill = |window: &mut Window, bounds, color: Hsla| {
                window.paint_quad(gpui_kit::quad(bounds, radius, color, px(0.), gpui_kit::transparent_black(), gpui_kit::BorderStyle::default()));
            };
            fill(window, track, track_color);
            let knob_bounds = Bounds::new(point(track.left(), track.top() + px(position)), size(px(TRACK_WIDTH), px(length)));
            fill(window, knob_bounds, knob_color);

            // Mouse: a press on the knob drags it; a press on the track
            // pages towards the pointer.
            let (down_list, down_grab) = (list.clone(), grab.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left || !hitbox.is_hovered(window) {
                    return;
                }
                cx.stop_propagation();
                if knob_bounds.contains(&event.position) {
                    down_grab.set(Some(f32::from(event.position.y - knob_bounds.top())));
                    down_list.scrollbar_drag_started();
                } else {
                    let page = px(viewport * if event.position.y < knob_bounds.top() { -1. } else { 1. });
                    down_list.scroll_by(page);
                }
                window.refresh();
            });
            let (move_list, move_grab) = (list.clone(), grab.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                let Some(grabbed) = move_grab.get() else { return };
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let position = f32::from(event.position.y - track.top()) - grabbed;
                let offset = offset_for_knob(position, length, track_length, max_offset);
                move_list.set_offset_from_scrollbar(point(px(0.), px(-offset)));
                window.refresh();
            });
            let up_list = list.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, _| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && grab.take().is_some() {
                    up_list.scrollbar_drag_ended();
                }
            });
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knob_shows_the_visible_share_and_gives_its_offset_back() {
        assert_eq!(knob(400., 400., 0., 0.), None);
        assert_eq!(knob(400., 400., 0., 400.), Some((0., 200.)));
        assert_eq!(knob(400., 400., 400., 400.), Some((200., 200.)));
        assert_eq!(offset_for_knob(100., 200., 400., 400.), 200.);
        assert_eq!(offset_for_knob(900., 200., 400., 400.), 400.);
        assert_eq!(offset_for_knob(0., 400., 400., 0.), 0.);
    }
}
