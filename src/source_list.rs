//! `List` with `.listStyle(.sidebar)`: sections, single and multiple
//! selection (click, ⌘-click, ⇧-click, arrow keys, ⌘A) and the source
//! list's selection colours. What a row shows is the caller's.
//!
//! The selection is kept in the list's state, or it is the application's
//! own (`SidebarList::bound`, a SwiftUI binding): then the list is told it
//! in every drawing and only says what it should become.

use std::hash::Hash;
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, RenderOnce, ScrollHandle, SharedString, Styled, Window, div, prelude::*, px, Hsla, Point, white,
};

use crate::controls::{Ink, text, BODY, SUBHEADLINE};

/// The selection and focus of a sidebar list. Keep it in an `Entity` owned by
/// your view: `cx.new(|cx| ListState::<String>::new(cx))`.
pub struct ListState<K> {
    selection: Vec<K>,
    anchor: Option<K>,
    /// The selection when `anchor` was set: ⇧-click and ⇧-arrow add the
    /// range from the anchor to it, as NSTableView does.
    base: Vec<K>,
    /// The row the keyboard moves from (the last one clicked or reached).
    cursor: Option<K>,
    order: Vec<K>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    multiple: bool,
    /// The parts of the list something else covers, as last drawn.
    insets: (f32, f32),
    /// The scroller that is always shown had its place in the last frame.
    scroller: bool,
    /// While its knob is dragged: the pointer's y and the offset at the start.
    drag: Rc<std::cell::Cell<Option<(Pixels, Pixels)>>>,
}

impl<K: Clone + Eq + Hash + 'static> ListState<K> {
    pub fn new(cx: &mut Context<Self>) -> Self {
        ListState {
            selection: Vec::new(),
            anchor: None,
            base: Vec::new(),
            cursor: None,
            order: Vec::new(),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            multiple: true,
            insets: (0., 0.),
            scroller: false,
            drag: Default::default(),
        }
    }
    /// `List(selection: Binding<K?>)` instead of `Binding<Set<K>>`.
    pub fn single_selection(mut self) -> Self {
        self.multiple = false;
        self
    }
    /// The selected keys, in list order.
    pub fn selection(&self) -> &[K] {
        &self.selection
    }
    pub fn is_selected(&self, key: &K) -> bool {
        self.selection.contains(key)
    }
    pub fn set_selection(&mut self, keys: impl IntoIterator<Item = K>, cx: &mut Context<Self>) {
        self.selection = keys.into_iter().collect();
        self.anchor = self.selection.first().cloned();
        self.base = self.selection.clone();
        self.cursor = self.selection.last().cloned();
        cx.notify();
    }
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus
    }
    pub fn scroll_handle(&self) -> &ScrollHandle {
        &self.scroll
    }
    /// Scrolls the row for `key` into view (`ScrollViewReader.scrollTo(id)`).
    pub fn scroll_to(&self, key: &K) {
        if let Some(index) = self.order.iter().position(|k| k == key) {
            self.scroll.scroll_to_item(index);
        }
    }

    fn sort_selection(&mut self) {
        let order = &self.order;
        self.selection.sort_by_key(|key| order.iter().position(|k| k == key).unwrap_or(usize::MAX));
        self.selection.dedup();
    }

    /// The selectable rows, top to bottom, as last drawn.
    pub fn order(&self) -> &[K] {
        &self.order
    }

    fn click(&mut self, key: &K, command: bool, shift: bool) {
        if self.multiple && shift {
            let anchor = self.anchor.clone().filter(|a| self.order.contains(a)).unwrap_or_else(|| key.clone());
            self.anchor.get_or_insert_with(|| anchor.clone());
            let (a, b) = (self.order.iter().position(|k| *k == anchor), self.order.iter().position(|k| k == key));
            if let (Some(a), Some(b)) = (a, b) {
                self.selection = self.base.clone();
                self.selection.extend_from_slice(&self.order[a.min(b)..=a.max(b)]);
            }
        } else if self.multiple && command {
            if let Some(found) = self.selection.iter().position(|k| k == key) {
                self.selection.remove(found);
            } else {
                self.selection.push(key.clone());
            }
            self.anchor = Some(key.clone());
            self.base = self.selection.clone();
        } else {
            self.selection = vec![key.clone()];
            self.anchor = Some(key.clone());
            self.base = self.selection.clone();
        }
        self.cursor = Some(key.clone());
        self.sort_selection();
    }

    fn step(&mut self, delta: isize, shift: bool) -> bool {
        if self.order.is_empty() {
            return false;
        }
        // The selection may have been set from outside since the last key.
        let cursor = self
            .cursor
            .clone()
            .filter(|c| self.selection.contains(c))
            .or_else(|| if delta > 0 { self.selection.last().cloned() } else { self.selection.first().cloned() });
        let current = cursor.as_ref().and_then(|c| self.order.iter().position(|k| k == c));
        let next = match current {
            Some(ix) => (ix as isize + delta).clamp(0, self.order.len() as isize - 1) as usize,
            None => if delta > 0 { 0 } else { self.order.len() - 1 },
        };
        let key = self.order[next].clone();
        if self.multiple && shift {
            let anchor = self.anchor.clone().filter(|a| self.order.contains(a)).unwrap_or_else(|| key.clone());
            if let Some(a) = self.order.iter().position(|k| *k == anchor) {
                self.selection = self.base.clone();
                self.selection.extend_from_slice(&self.order[a.min(next)..=a.max(next)]);
            }
            self.sort_selection();
        } else {
            self.selection = vec![key.clone()];
            self.anchor = Some(key.clone());
            self.base = self.selection.clone();
        }
        self.cursor = Some(key);
        self.scroll.scroll_to_item(next);
        true
    }
}

/// The legacy scroller of the sidebar list (`NSScroller.preferredScrollerStyle
/// == .legacy`: a mouse is connected, or "Show scroll bars: Always"),
/// measured on SwiftUI (macOS 27, 2x): the rows give up 17 pt; the
/// track is 11 pt wide, 3 pt from the sidebar's edge, and ends 11 pt under
/// the top inset and 11.5 pt above the bottom one.
pub const LEGACY_GUTTER: f32 = 17.;
const TRACK_WIDTH: f32 = 11.;
const TRACK_SIDE: f32 = 3.;
const TRACK_TOP: f32 = 11.;
const TRACK_BOTTOM: f32 = 11.5;
const KNOB_MIN: f32 = 20.;

impl<K: Clone + Eq + Hash + 'static> ListState<K> {
    /// The track and knob of the legacy scroller, to be placed over the
    /// whole list (absolute, in the list's own container). `None` with
    /// overlay scrollers or while everything fits.
    pub fn legacy_scroller(&self, ink: &Ink) -> Option<gpui_kit::Stateful<gpui_kit::Div>> {
        if !self.scroller {
            return None;
        }
        // Measured over the sidebar in SwiftUI: track 218 and knob 167
        // on 238 (light), 56 and 98 on 43 (dark). The knob is drawn over the track.
        let (track_color, knob_color) = if ink.dark {
            (gpui_kit::rgba(0xffffff10), gpui_kit::rgba(0xffffff36))
        } else {
            (gpui_kit::rgba(0x00000015), gpui_kit::rgba(0x0000003c))
        };
        let (top, bottom) = self.insets;
        let viewport = f32::from(self.scroll.bounds().size.height);
        let overflow = f32::from(self.scroll.max_offset().y);
        let visible = (viewport - top - bottom).max(0.);
        let track = (visible - TRACK_TOP - TRACK_BOTTOM).max(0.);
        let scrolled = -f32::from(self.scroll.offset().y);
        let length = (track * visible / (visible + overflow)).max(KNOB_MIN).min(track);
        let travel = track - length;
        let position = if overflow > 0. { travel * (scrolled / overflow).clamp(0., 1.) } else { 0. };
        let (page_handle, press_handle, move_handle) = (self.scroll.clone(), self.scroll.clone(), self.scroll.clone());
        let (press_drag, move_drag, up_drag) = (self.drag.clone(), self.drag.clone(), self.drag.clone());
        Some(
            div()
                .id("source-list-scroller")
                .absolute()
                .top(px(top + TRACK_TOP))
                .right(px(TRACK_SIDE))
                .w(px(TRACK_WIDTH))
                .h(px(track))
                .rounded(px(TRACK_WIDTH / 2.))
                .bg(track_color)
                // A click in the track: one page toward it.
                .on_mouse_down(MouseButton::Left, move |event, window, _| {
                    let y = f32::from(event.position.y - page_handle.bounds().origin.y) - top - TRACK_TOP;
                    let to = if y < position { scrolled - visible } else { scrolled + visible };
                    let to = to.clamp(0., f32::from(page_handle.max_offset().y));
                    page_handle.set_offset(gpui_kit::point(page_handle.offset().x, px(-to)));
                    window.refresh();
                })
                .child(
                    div()
                        .id("source-list-knob")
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
                    gpui_kit::canvas(
                        |_, _, _| (),
                        move |_, _, window, _| {
                            window.on_mouse_event(move |event: &gpui_kit::MouseMoveEvent, _, window, _| {
                                let Some((start_y, start_offset)) = move_drag.get() else { return };
                                if travel <= 0. {
                                    return;
                                }
                                let overflow = f32::from(move_handle.max_offset().y);
                                let moved = f32::from(event.position.y - start_y) * overflow / travel;
                                let to = (-f32::from(start_offset) + moved).clamp(0., overflow);
                                move_handle.set_offset(gpui_kit::point(move_handle.offset().x, px(-to)));
                                window.refresh();
                            });
                            window.on_mouse_event(move |_: &gpui_kit::MouseUpEvent, _, _, _| up_drag.set(None));
                        },
                    )
                    .absolute()
                    .size_0(),
                ),
        )
    }
}

/// The fill of a selected row of a source list: the accent colour (a little darker in the light appearance) in the
/// focused list of the key window, a clear grey otherwise. Measured on macOS 27.
pub fn selected_row(emphasized: bool, ink: &Ink) -> Hsla {
    match (emphasized, ink.dark) {
        (false, true) => white().opacity(0.137),
        (false, false) => gpui_kit::black().opacity(0.086),
        (true, true) => ink.accent,
        (true, false) => {
            let color = ink.accent.to_rgb();
            gpui_kit::Rgba { r: color.r * 0.95, g: color.g * 0.95, b: color.b * 0.965, a: color.a }.into()
        }
    }
}

/// What a row builder is told about its row.
#[derive(Clone, Copy, Debug, Default)]
pub struct RowState {
    pub selected: bool,
    /// Selected in the focused list of the key window: the row is filled with
    /// the accent colour and its text should be white
    /// (secondary text white at 0.8).
    pub emphasized: bool,
}

type RowBuilder = Box<dyn FnOnce(RowState, &mut Window, &mut App) -> AnyElement>;

type PlainBuilder = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;
type Tap = Rc<dyn Fn(&mut Window, &mut App)>;

enum Item<K> {
    Header(SharedString),
    Row(K, RowBuilder),
    Plain(PlainBuilder, Option<Tap>),
}

/// The colours of the words of a list, where they are not the ink's: a sidebar's material changes them.
#[derive(Clone, Copy, Debug)]
pub struct ListColors {
    pub title: Hsla,
    pub header: Hsla,
}

/// `List(selection:) { Section(header) { rows } }.listStyle(.sidebar)`.
///
/// ```ignore
/// SidebarList::new("library", &self.list, &ink)
///     .header("December 2026")
///     .row(id.clone(), move |row, _, cx| recording_row(&recording, row, cx))
///     .on_selection_change(cx.listener(|this, keys: &Vec<String>, _, cx| this.selection_changed(keys, cx)))
///     .context_menu(|key, at, window, cx| show_menu(entries(key), at, window, cx))
///     .on_delete(cx.listener(|this, _, window, cx| this.ask_to_trash(window, cx)))   // .onDeleteCommand
/// ```
///
/// A secondary click on a row outside the selection selects that row first,
/// as AppKit does. Give it a flexible height (`flex_1`) in a column.
#[derive(IntoElement)]
pub struct SidebarList<K: Clone + Eq + Hash + 'static> {
    id: ElementId,
    ink: Ink,
    state: Entity<ListState<K>>,
    items: Vec<Item<K>>,
    on_change: Option<Rc<dyn Fn(&Vec<K>, &mut Window, &mut App)>>,
    context_menu: Option<Rc<dyn Fn(&K, Point<Pixels>, &mut Window, &mut App)>>,
    on_delete: Option<Rc<dyn Fn(&(), &mut Window, &mut App)>>,
    on_activate: Option<Rc<dyn Fn(&K, &mut Window, &mut App)>>,
    bound: Option<Vec<K>>,
    selection_menu: Option<Rc<dyn Fn(&[K], Point<Pixels>, &mut Window, &mut App)>>,
    insets: Option<(f32, f32)>,
    colors: Option<ListColors>,
}

impl<K: Clone + Eq + Hash + 'static> SidebarList<K> {
    pub fn new(id: impl Into<ElementId>, state: &Entity<ListState<K>>, ink: &Ink) -> Self {
        SidebarList { id: id.into(), ink: *ink, state: state.clone(), items: Vec::new(), on_change: None, context_menu: None, on_delete: None, on_activate: None, bound: None, selection_menu: None, insets: None, colors: None }
    }
    /// A `Section` header; the rows added after it belong to that section.
    pub fn header(mut self, title: impl Into<SharedString>) -> Self {
        self.items.push(Item::Header(title.into()));
        self
    }
    /// A selectable row (`.tag(key)`).
    pub fn row<E: IntoElement>(mut self, key: K, build: impl FnOnce(RowState, &mut Window, &mut App) -> E + 'static) -> Self {
        self.items.push(Item::Row(key, Box::new(move |state, window, cx| build(state, window, cx).into_any_element())));
        self
    }
    /// The selection is the application's: `keys` now. A click or a key only tells `on_selection_change` what it
    /// should become.
    pub fn bound(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        self.bound = Some(keys.into_iter().collect());
        self
    }
    /// A row that cannot be selected; `on_tap` hears a press on it.
    pub fn plain_row<E: IntoElement>(mut self, build: impl FnOnce(&mut Window, &mut App) -> E + 'static, on_tap: Option<Rc<dyn Fn(&mut Window, &mut App)>>) -> Self {
        self.items.push(Item::Plain(Box::new(move |window, cx| build(window, cx).into_any_element()), on_tap));
        self
    }
    /// `.contextMenu(forSelectionType:)`: the right button (or a click with control) on a selected row is for the
    /// whole selection, on another row for that one alone, and the selection stays as it is.
    pub fn selection_menu(mut self, show: impl Fn(&[K], Point<Pixels>, &mut Window, &mut App) + 'static) -> Self {
        self.selection_menu = Some(Rc::new(show));
        self
    }
    /// `.safeAreaInset`: the list fills its place and scrolls under what covers its first `top` and last `bottom`
    /// points. The scroller that is always shown is then the caller's to put over it (`ListState::legacy_scroller`).
    pub fn insets(mut self, top: f32, bottom: f32) -> Self {
        self.insets = Some((top, bottom));
        self
    }
    pub fn colors(mut self, colors: ListColors) -> Self {
        self.colors = Some(colors);
        self
    }
    /// The new selection, in list order.
    pub fn on_selection_change(mut self, handler: impl Fn(&Vec<K>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
    /// `.contextMenu` of the rows: shows the menu at the pointer, for the row
    /// under it, after the selection was adjusted.
    pub fn context_menu(mut self, show: impl Fn(&K, Point<Pixels>, &mut Window, &mut App) + 'static) -> Self {
        self.context_menu = Some(Rc::new(show));
        self
    }
    /// `.onDeleteCommand`: ⌫ or ⌦ with the list focused.
    pub fn on_delete(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_delete = Some(Rc::new(handler));
        self
    }
    /// Double-click on a row.
    pub fn on_activate(mut self, handler: impl Fn(&K, &mut Window, &mut App) + 'static) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }
}

impl<K: Clone + Eq + Hash + 'static> RenderOnce for SidebarList<K> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = self.ink;
        let colors = self.colors.unwrap_or(ListColors { title: ink.label, header: ink.tertiary });
        let order: Vec<K> = self.items.iter().filter_map(|i| if let Item::Row(k, _) = i { Some(k.clone()) } else { None }).collect();
        let covered = self.insets.is_some();
        let insets = self.insets.unwrap_or_default();
        let legacy = covered && crate::symbols::legacy_scrollers();
        let bound = self.bound;
        let is_bound = bound.is_some();
        let (focus, scroll, reserved) = self.state.update(cx, |state, _| {
            state.order = order;
            state.insets = insets;
            if let Some(keys) = bound {
                state.selection = keys;
                state.sort_selection();
            }
            // What the last layout says: the scroller is there when the rows do not fit.
            state.scroller = legacy && state.scroll.max_offset().y > px(0.5);
            (state.focus.clone(), state.scroll.clone(), state.scroller)
        });
        let emphasized_list = focus.is_focused(window) && window.is_window_active();
        let mut column = div()
            .id(self.id.clone())
            .track_focus(&focus)
            .track_scroll(&scroll)
            .overflow_y_scroll()
            .size_full()
            .flex()
            .flex_col()
            .pl(px(10.))
            .pr(px(10. + if reserved { LEGACY_GUTTER } else { 0. }))
            .pt(px(insets.0))
            .pb(px(10. + insets.1))
            .text_size(px(BODY))
            .line_height(px(crate::controls::line(BODY)))
            .text_color(ink.label);
        if legacy {
            // The next layout tells whether the scroller is (still) needed.
            let (handle, state) = (scroll.clone(), self.state.clone());
            column = column.child(
                gpui_kit::canvas(
                    |_, _, _| (),
                    move |_, _, window, cx| {
                        if (handle.max_offset().y > px(0.5)) != reserved {
                            state.update(cx, |_, cx| cx.notify());
                            window.refresh();
                        }
                    },
                )
                .absolute()
                .size_0(),
            );
        }
        // Under a covering bar the first header stands further from the top (both measured on SwiftUI).
        let tops = if covered { (10.5, 15.5) } else { (3., 16.) };
        let mut first = true;
        // Adjacent selected rows are drawn as one block, as the source list does.
        let selected_rows: Vec<bool> = {
            let state = self.state.read(cx);
            self.items.iter().map(|item| matches!(item, Item::Row(key, _) if state.is_selected(key))).collect()
        };
        for (index, item) in self.items.into_iter().enumerate() {
            let joins_above = index > 0 && selected_rows[index - 1];
            let joins_below = selected_rows.get(index + 1).copied().unwrap_or(false);
            match item {
                Item::Header(title) => {
                    column = column.child(
                        text(SUBHEADLINE)
                            .flex_none()
                            .px(px(4.))
                            .pt(px(if first { tops.0 } else { tops.1 }))
                            .pb(px(2.5))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(colors.header)
                            .child(title),
                    );
                }
                Item::Plain(build, on_tap) => {
                    let content = build(window, cx);
                    let focus_click = focus.clone();
                    column = column.child(div().flex_none().w_full().px(px(6.)).py(px(4.)).on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.focus(&focus_click, cx);
                        if let Some(on_tap) = &on_tap {
                            on_tap(window, cx);
                        }
                    }).child(content));
                }
                Item::Row(key, build) => {
                    let selected = self.state.read(cx).is_selected(&key);
                    let row_state = RowState { selected, emphasized: selected && emphasized_list };
                    let content = build(row_state, window, cx);
                    let (state, on_change, key_click) = (self.state.clone(), self.on_change.clone(), key.clone());
                    let (state_menu, on_change_menu, key_menu, menu) = (self.state.clone(), self.on_change.clone(), key.clone(), self.context_menu.clone());
                    let (on_activate, key_activate) = (self.on_activate.clone(), key.clone());
                    let focus_click = focus.clone();
                    let (state_selection, key_selection, selection_menu) = (self.state.clone(), key.clone(), self.selection_menu.clone());
                    let show_for_selection = Rc::new(move |at: Point<Pixels>, window: &mut Window, cx: &mut App| {
                        let Some(show) = &selection_menu else { return };
                        let keys = state_selection.read(cx).selection.clone();
                        let keys = if keys.contains(&key_selection) { keys } else { vec![key_selection.clone()] };
                        show(&keys, at, window, cx);
                    });
                    let show_with_control = show_for_selection.clone();
                    let row = div()
                        .flex_none()
                        .w_full()
                        .px(px(6.))
                        .py(px(4.))
                        .rounded_t(px(if selected && joins_above { 0. } else { 8. }))
                        .rounded_b(px(if selected && joins_below { 0. } else { 8. }))
                        .when(selected, |this| this.bg(selected_row(row_state.emphasized, &ink)))
                        .text_color(if row_state.emphasized { white() } else { colors.title })
                        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            if event.modifiers.control {
                                show_with_control(event.position, window, cx);
                                return;
                            }
                            window.focus(&focus_click, cx);
                            let keys = change(&state, is_bound, cx, |state| state.click(&key_click, event.modifiers.platform, event.modifiers.shift));
                            if let Some(handler) = &on_change {
                                handler(&keys, window, cx);
                            }
                            if event.click_count == 2 {
                                if let Some(handler) = &on_activate {
                                    handler(&key_activate, window, cx);
                                }
                            }
                        })
                        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            show_for_selection(event.position, window, cx);
                            let Some(menu) = &menu else { return };
                            let changed = state_menu.update(cx, |state, cx| {
                                if state.is_selected(&key_menu) {
                                    None
                                } else {
                                    state.click(&key_menu, false, false);
                                    cx.notify();
                                    Some(state.selection.clone())
                                }
                            });
                            if let (Some(keys), Some(handler)) = (changed, &on_change_menu) {
                                handler(&keys, window, cx);
                            }
                            menu(&key_menu, event.position, window, cx);
                        })
                        .child(content);
                    column = column.child(row);
                }
            }
            first = false;
        }
        let (state, on_change, on_delete) = (self.state.clone(), self.on_change.clone(), self.on_delete.clone());
        // Edit ▸ Select All with the list focused.
        let (all_state, all_change) = (self.state.clone(), self.on_change.clone());
        column
            .on_action(move |_: &gpui_kit::component::input::SelectAll, window, cx| {
                if !all_state.read(cx).multiple {
                    return;
                }
                let keys = change(&all_state, is_bound, cx, |s| s.selection = s.order.clone());
                if let Some(handler) = &all_change {
                    handler(&keys, window, cx);
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let modifiers = event.keystroke.modifiers;
                let plain = !modifiers.platform && !modifiers.alt;
                let keys = match event.keystroke.key.as_str() {
                    "up" | "down" if plain && !state.read(cx).order.is_empty() => {
                        let delta = if event.keystroke.key == "up" { -1 } else { 1 };
                        change(&state, is_bound, cx, |s| {
                            s.step(delta, modifiers.shift);
                        })
                    }
                    "a" if modifiers.platform && state.read(cx).multiple => change(&state, is_bound, cx, |s| s.selection = s.order.clone()),
                    "backspace" | "delete" if !modifiers.modified() => {
                        if let Some(handler) = &on_delete {
                            handler(&(), window, cx);
                            cx.stop_propagation();
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(handler) = &on_change {
                    handler(&keys, window, cx);
                }
            })
    }
}

/// Lets `work` change the selection and gives what it became. A bound selection is the application's: the list keeps
/// the one it was told until it is told another.
fn change<K: Clone + Eq + Hash + 'static>(state: &Entity<ListState<K>>, is_bound: bool, cx: &mut App, work: impl FnOnce(&mut ListState<K>)) -> Vec<K> {
    state.update(cx, |state, cx| {
        let told = state.selection.clone();
        work(state);
        cx.notify();
        if is_bound { std::mem::replace(&mut state.selection, told) } else { state.selection.clone() }
    })
}

impl<K: 'static> Focusable for ListState<K> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;

    fn list(order: &'static [&'static str], cx: &mut TestAppContext) -> Entity<ListState<&'static str>> {
        cx.new(|cx| {
            let mut state = ListState::new(cx);
            state.order = order.to_vec();
            state
        })
    }

    #[gpui_kit::test]
    fn clicks_with_command_and_shift(cx: &mut TestAppContext) {
        list(&["a", "b", "c", "d", "e"], cx).update(cx, |s, _| {
            let mut after = |key, command, shift| {
                s.click(&key, command, shift);
                s.selection.clone()
            };
            assert_eq!(after("b", false, false), ["b"]);
            assert_eq!(after("d", false, true), ["b", "c", "d"]);
            // The other way the range is replaced: the anchor stays.
            assert_eq!(after("a", false, true), ["a", "b"]);
            assert_eq!(after("e", true, false), ["a", "b", "e"]);
            assert_eq!(after("a", true, false), ["b", "e"]);
            // Shift after command keeps what was selected and adds the range from the row clicked last.
            assert_eq!(after("c", false, true), ["a", "b", "c", "e"]);
            assert_eq!(after("c", false, false), ["c"]);
        });
    }

    #[gpui_kit::test]
    fn arrows_move_and_extend(cx: &mut TestAppContext) {
        list(&["a", "b", "c"], cx).update(cx, |s, _| {
            let mut after = |delta, shift| {
                assert!(s.step(delta, shift));
                s.selection.clone()
            };
            assert_eq!(after(1, false), ["a"]);
            assert_eq!(after(1, false), ["b"]);
            assert_eq!(after(1, true), ["b", "c"]);
            assert_eq!(after(1, true), ["b", "c"]);
            assert_eq!(after(-1, true), ["b"]);
            assert_eq!(after(-1, false), ["a"]);
            assert_eq!(after(-1, false), ["a"]);
        });
        list(&[], cx).update(cx, |s, _| assert!(!s.step(1, false)));
    }

    #[gpui_kit::test]
    fn a_bound_selection_changes_only_when_the_application_says_so(cx: &mut TestAppContext) {
        let state = list(&["a", "b"], cx);
        cx.update(|cx| {
            assert_eq!(change(&state, true, cx, |s| s.click(&"b", false, false)), ["b"]);
            assert!(state.read(cx).selection().is_empty());
            assert_eq!(change(&state, false, cx, |s| s.click(&"b", false, false)), ["b"]);
            assert_eq!(state.read(cx).selection(), ["b"]);
        });
    }
}
