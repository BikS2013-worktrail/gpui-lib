//! `ScrollViewReader { ScrollView { LazyVStack { … } } }` for long lists:
//! only the rows near the viewport are built and laid out, rows may have any
//! height, and `scroll_to_item` behaves like `ScrollViewProxy.scrollTo`.
//!
//! This wraps GPUI's `list`. Rows that were never on screen have no measured
//! height yet; they count with the estimate given to [`LazyListState::new`],
//! so the scroller's size is an estimate that gets exact as rows are shown.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::{
    AnyElement, App, InteractiveElement, ListAlignment, Point, ScrollHandle, ListOffset, ParentElement, Pixels, Styled, Window, canvas, div, list, point, px,
};
use gpui_kit::component::scroll::Scrollbar;


/// Rows within this distance above and below the viewport are built too, so
/// scrolling does not show rows popping in.
const OVERDRAW: f32 = 600.;

/// The scroll position and the measured row heights of a [`lazy_list`]. Keep
/// it in your view (it is a cheap handle; clones share the same list).
#[derive(Clone)]
pub struct LazyListState {
    list: gpui_kit::ListState,
    estimate: Pixels,
    /// Bumped by every scroll request, so a running animation stops when a
    /// newer request arrives.
    generation: Rc<Cell<u64>>,
    /// The width the rows were last laid out at. GPUI's `list` forgets every
    /// height, the estimates included, when its width changes (and on its
    /// first layout); `lazy_list` puts the estimates back when it sees that.
    width: Rc<Cell<Option<Pixels>>>,
}

impl LazyListState {
    /// A list of `item_count` rows. `estimated_row_height` stands in for the
    /// height of every row that has not been laid out yet.
    pub fn new(item_count: usize, estimated_row_height: Pixels) -> Self {
        Self {
            list: gpui_kit::ListState::new(item_count, ListAlignment::Top, px(OVERDRAW))
                .with_uniform_item_height(estimated_row_height),
            estimate: estimated_row_height,
            generation: Rc::new(Cell::new(0)),
            width: Rc::new(Cell::new(None)),
        }
    }

    pub fn item_count(&self) -> usize {
        self.list.item_count()
    }

    /// The rows changed entirely (another recording, another filter): start
    /// again at the top with `item_count` rows.
    pub fn reset(&self, item_count: usize) {
        self.bump();
        self.list.reset_with_uniform_height(item_count, self.estimate);
    }

    /// The rows in `old_range` were replaced by `count` new rows; the scroll
    /// position is kept.
    pub fn splice(&self, old_range: Range<usize>, count: usize) {
        self.list.splice(old_range, count);
        self.apply_estimate();
    }

    /// The content of the rows in `range` changed and their height may have
    /// too (an edited line, a renamed speaker). The scroll position is kept.
    pub fn remeasure_items(&self, range: Range<usize>) {
        self.list.remeasure_items(range);
    }

    /// Every row may have another height now (the pane was resized).
    pub fn remeasure(&self) {
        self.list.remeasure();
    }

    /// The index of the row at the top edge of the viewport.
    pub fn first_visible_item(&self) -> usize {
        self.list.logical_scroll_top().item_ix
    }

    /// Whether row `index` is at least partly inside the viewport.
    pub fn is_item_visible(&self, index: usize) -> bool {
        let viewport = self.list.viewport_bounds();
        self.list
            .bounds_for_item(index)
            .is_some_and(|item| item.bottom() > viewport.top() && item.top() < viewport.bottom())
    }

    /// The wrapped `gpui_kit::ListState`, for what this type does not cover.
    pub fn gpui_state(&self) -> &gpui_kit::ListState {
        &self.list
    }

    /// `proxy.scrollTo(id, anchor:)`, or with `animation` set to a duration
    /// `withAnimation(.easeInOut(duration:)) { proxy.scrollTo(id, anchor:) }`.
    ///
    /// A row further away than about one and a half viewports is not scrolled
    /// to over the whole distance: the list jumps next to it and animates the
    /// last viewport's height, so the rows in between are never built.
    pub fn scroll_to_item(
        &self,
        index: usize,
        anchor: ScrollAnchor,
        animation: Option<Duration>,
        window: &mut Window,
        _cx: &mut App,
    ) {
        if index >= self.item_count() {
            return;
        }
        let generation = self.bump();
        let Some(duration) = animation.filter(|duration| !duration.is_zero()) else {
            match self.distance(index, anchor, window.scale_factor()) {
                Some(distance) => self.list.scroll_by(distance),
                None => self.place(index, anchor),
            }
            window.refresh();
            self.clone().settle(generation, index, anchor, 3, window);
            return;
        };

        let viewport = self.list.viewport_bounds().size.height;
        let total = match self.distance(index, anchor, window.scale_factor()) {
            Some(distance) if distance.abs() <= viewport * 1.5 => distance,
            _ => {
                let forward = index > self.first_visible_item();
                self.place(index, anchor);
                if forward {
                    self.list.scroll_by(-viewport);
                    viewport
                } else {
                    self.list.scroll_by(viewport);
                    -viewport
                }
            }
        };
        window.refresh();
        self.clone().animate(generation, index, anchor, Instant::now(), duration, total, px(0.), window);
    }

    /// Gives every row without a measured height the estimated one. Measured
    /// rows keep their height as their estimate and are laid out again when
    /// they are next on screen.
    fn apply_estimate(&self) {
        let _ = self.list.clone().with_uniform_item_height(self.estimate);
    }

    fn bump(&self) -> u64 {
        let next = self.generation.get() + 1;
        self.generation.set(next);
        next
    }

    /// How far the list has to scroll forward to put row `index` at `anchor`;
    /// `None` when the row is not laid out (far away, or above the top row).
    /// `scale`: device pixels per point.
    fn distance(&self, index: usize, anchor: ScrollAnchor, scale: f32) -> Option<Pixels> {
        let item = self.list.bounds_for_item(index)?;
        let viewport = self.list.viewport_bounds();
        let wanted_top = match anchor {
            ScrollAnchor::Top => viewport.top(),
            // On a whole device pixel, the lower one (measured on the Swift
            // app at 2x: a line centred at 176.25 pt sits at 176.5).
            ScrollAnchor::Center => {
                viewport.top() + ((viewport.size.height - item.size.height) / 2. * scale).ceil() / scale
            }
            ScrollAnchor::Bottom => viewport.bottom() - item.size.height,
        };
        Some(item.top() - wanted_top)
    }

    /// Puts a row that is not laid out at `anchor`, using the estimated
    /// height for it and for the unmeasured rows above it. `settle` makes the
    /// position exact after the next layout.
    fn place(&self, index: usize, anchor: ScrollAnchor) {
        self.list.scroll_to(ListOffset { item_ix: index, offset_in_item: px(0.) });
        let room = (self.list.viewport_bounds().size.height - self.estimate).max(px(0.));
        match anchor {
            ScrollAnchor::Top => {}
            ScrollAnchor::Center => self.list.scroll_by(-room / 2.),
            ScrollAnchor::Bottom => self.list.scroll_by(-room),
        }
    }

    /// After a layout the row's real height and position are known: correct
    /// what the estimate got wrong.
    fn settle(self, generation: u64, index: usize, anchor: ScrollAnchor, rounds: usize, window: &mut Window) {
        if rounds == 0 {
            return;
        }
        window.on_next_frame(move |window, _| {
            if self.generation.get() != generation {
                return;
            }
            if let Some(distance) = self.distance(index, anchor, window.scale_factor())
                && distance.abs() > px(0.1)
            {
                self.list.scroll_by(distance);
                window.refresh();
            }
            self.settle(generation, index, anchor, rounds - 1, window);
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn animate(
        self,
        generation: u64,
        index: usize,
        anchor: ScrollAnchor,
        started: Instant,
        duration: Duration,
        total: Pixels,
        travelled: Pixels,
        window: &mut Window,
    ) {
        window.on_next_frame(move |window, _| {
            if self.generation.get() != generation {
                return;
            }
            let t = (started.elapsed().as_secs_f32() / duration.as_secs_f32()).min(1.);
            // easeInOut
            let eased = if t < 0.5 { 2. * t * t } else { 1. - (-2. * t + 2.).powi(2) / 2. };
            // With the row laid out the remaining distance is exact; until
            // then go by what was already travelled.
            let step = match self.distance(index, anchor, window.scale_factor()) {
                Some(remaining) => remaining - total * (1. - eased),
                None => total * eased - travelled,
            };
            self.list.scroll_by(step);
            window.refresh();
            if t < 1. {
                self.animate(generation, index, anchor, started, duration, total, travelled + step, window);
            } else {
                self.settle(generation, index, anchor, 2, window);
            }
        });
    }
}

/// A lazily built, scrolling column of rows of any height, with the overlay
/// scroller. `render_row` is called for the rows near the viewport only.
/// Give the element a size (`flex_1()`, `h(..)`), as a `ScrollView` has one.
///
/// ```ignore
/// lazy_list(&self.lines, cx.processor(|this, index: usize, _window, cx| {
///     this.line_row(index, cx).into_any_element()
/// }))
/// ```
pub fn lazy_list(
    state: &LazyListState,
    render_row: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> gpui_kit::Div {
    let tracked = state.clone();
    div()
        .relative()
        .overflow_hidden()
        // The list scrolls itself; a scroll view around it must not move too.
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .child(list(state.list.clone(), render_row).size_full())
        .child(
            canvas(
                move |bounds, window, _| {
                    let width = Some(bounds.size.width);
                    if tracked.width.replace(width) != width {
                        let state = tracked.clone();
                        window.on_next_frame(move |window, _| {
                            state.apply_estimate();
                            window.refresh();
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(Scrollbar::vertical(&state.list))
}

// MARK: a column that is laid out whole

/// `UnitPoint` anchors of `ScrollViewProxy.scrollTo(_:anchor:)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAnchor {
    Top,
    Center,
    Bottom,
}

/// The offset that puts child `index` of the scroll container at `anchor`,
/// or `None` before the first layout.
pub fn offset_for_item(handle: &ScrollHandle, index: usize, anchor: ScrollAnchor) -> Option<Point<Pixels>> {
    let item = handle.bounds_for_item(index)?;
    let viewport = handle.bounds();
    let offset = handle.offset();
    let item_top = item.top() - viewport.top() - offset.y;
    let target = match anchor {
        ScrollAnchor::Top => item_top,
        ScrollAnchor::Center => item_top - (viewport.size.height - item.size.height) / 2.,
        ScrollAnchor::Bottom => item_top - (viewport.size.height - item.size.height),
    };
    let max = handle.max_offset().y.max(px(0.));
    Some(point(offset.x, -target.clamp(px(0.), max)))
}

/// `proxy.scrollTo(id, anchor:)`: jumps so that child `index` of the scroll
/// container (a `div().track_scroll(&handle).overflow_y_scroll()` whose
/// children are the rows) sits at `anchor`.
pub fn scroll_to_item(handle: &ScrollHandle, index: usize, anchor: ScrollAnchor) {
    if let Some(offset) = offset_for_item(handle, index, anchor) {
        handle.set_offset(offset);
    }
}

/// `withAnimation(.easeInOut(duration:)) { proxy.scrollTo(id, anchor:) }`.
pub fn scroll_to_item_animated(
    handle: &ScrollHandle,
    index: usize,
    anchor: ScrollAnchor,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(target) = offset_for_item(handle, index, anchor) else { return };
    let start = handle.offset();
    let handle = handle.clone();
    let window_handle = window.window_handle();
    let started = std::time::Instant::now();
    cx.spawn(async move |cx| {
        loop {
            let t = (started.elapsed().as_secs_f32() / duration.as_secs_f32().max(0.001)).min(1.);
            // easeInOut
            let eased = if t < 0.5 { 2. * t * t } else { 1. - (-2. * t + 2.).powi(2) / 2. };
            handle.set_offset(point(start.x, start.y + (target.y - start.y) * eased));
            if window_handle.update(cx, |_, window, _| window.refresh()).is_err() || t >= 1. {
                break;
            }
            cx.background_executor().timer(Duration::from_millis(8)).await;
        }
    })
    .detach();
}
