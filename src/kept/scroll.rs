//! The scroll bars.

use gpui_kit::{App, Div, ElementId, Stateful, Window};
use crate::controls;

use super::control_ink;

/// The width an always visible scroll bar takes from the content.
pub const LEGACY_SCROLLER_WIDTH: f32 = controls::SCROLL_BAR;

/// Whether this Mac shows scroll bars always, which take their width from the content.
pub fn uses_legacy_scrollers() -> bool {
    crate::symbols::legacy_scrollers()
}

/// The always visible scroll bar of a view `viewport` high that shows `content` points, scrolled by
/// `offset`: [`LEGACY_SCROLLER_WIDTH`] wide. `scroll` gets the new offset when the user drags it or
/// presses above or below its thumb.
#[allow(clippy::too_many_arguments)]
pub fn scroll_bar(
    id: impl Into<ElementId>,
    viewport: f32,
    content: f32,
    offset: f32,
    scroll: impl Fn(f32, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<Stateful<Div>> {
    let ink = control_ink(window);
    controls::scroll_bar(id, viewport, content, offset, &ink, scroll, window, cx)
}

/// The thin bar of the other setting ("Show scroll bars: when scrolling"), over the content at its
/// trailing edge; `strength` goes from 1 to 0 while it fades.
pub fn thin_scroll_bar(viewport: f32, content: f32, offset: f32, strength: f32, window: &Window) -> Option<Div> {
    controls::thin_bar(viewport, content, offset, strength, &control_ink(window))
}
