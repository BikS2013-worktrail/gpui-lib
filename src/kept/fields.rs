//! Text fields and the text editor: the kit's editing engine (`InputState`, `TextareaState`) in the
//! library's frames.
//!
//! What a field did as an `NSTextField` is kept here where the kit does otherwise:
//!
//! * the text is told to the model one turn later and read at that moment, so the model never gets
//!   an older text than the field shows;
//! * [`TextField::follow`] brings the field in step with its setting without undoing what is typed
//!   meanwhile (a drawing may still see the model's older text);
//! * Return tells the text, ends the editing and selects the text, and is heard by nothing else;
//! * a field that gets the keyboard by `Tab` or from the program has its text selected.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use gpui_kit::component::input::{Enter, Escape, IndentInline, InputEvent, InputState, OutdentInline, TextareaState};
use gpui_kit::{
    App, AppContext, Div, Entity, FocusHandle, Focusable, InteractiveElement, ParentElement, SharedString, Styled, Subscription,
    TextAlign, Window, div, px,
};
use crate::controls::{self, Typing};

#[cfg(target_os = "macos")]
use super::accessibility::make_findable;

/// Off macOS there is nothing to repair: the gap `accessibility` closes is between GPUI and AppKit.
#[cfg(not(target_os = "macos"))]
fn make_findable(_: &Window, _: &mut App) {}
use super::focus::{GROWING_KEY_CONTEXT, InsertLineBreak, focus_next_control, focus_prev_control, register_stop};
use super::{CONTROL_HEIGHT, Common, control_ink, later};

/// How a text field is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFieldStyle {
    /// `.textFieldStyle(.roundedBorder)`: the frame with rounded corners.
    RoundedBorder,
    /// A `TextField` in a grouped `Form` (automatic style): no frame, the text at the trailing edge.
    FormRow,
    /// `.textFieldStyle(.plain)`: no frame, leading text.
    Plain,
}

/// What a text field reports.
#[derive(Clone, Debug, PartialEq)]
pub enum TextFieldEvent {
    /// The text after each edit.
    Changed(String),
    /// Return was pressed (`.onSubmit`), with the text.
    Submitted(String),
    /// Editing ended (the field lost the keyboard, or Return), with the text.
    EditingEnded(String),
}

type OnEvent = Rc<dyn Fn(TextFieldEvent, &mut Window, &mut App)>;
type OnCommand = Rc<RefCell<Option<Rc<dyn Fn(FieldCommand, &mut Window, &mut App)>>>>;

/// A key a field leaves to its window, besides its own events: for the default and the cancel button
/// of a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldCommand {
    Return,
    Escape,
}

/// The texts a field told its model of that the model has not shown yet.
#[derive(Default)]
struct Echo {
    /// The model's text at the last look.
    model: Option<String>,
    told: VecDeque<String>,
}

impl Echo {
    /// Whether the model's text `now` is to be put in the field that shows `shown`.
    fn takes(&mut self, now: &str, shown: &str) -> bool {
        let changed = self.model.as_deref() != Some(now);
        self.model = Some(now.to_string());
        if now == shown {
            self.told.clear();
            return false;
        }
        if !changed {
            // The model has not heard of what is typed yet, or has refused it.
            return false;
        }
        if let Some(at) = self.told.iter().position(|told| told == now) {
            // An older text of the field's own on its way back.
            self.told.drain(..=at);
            return false;
        }
        self.told.clear();
        true
    }

    fn tell(&mut self, text: &str) {
        self.told.push_back(text.to_string());
        // Only for a model that never answers.
        if self.told.len() > 64 {
            self.told.pop_front();
        }
    }
}

/// `TextField` or `SecureField`.
pub struct TextField {
    common: Common,
    state: Entity<InputState>,
    style: TextFieldStyle,
    typing: RefCell<Typing>,
    width: Cell<f32>,
    echo: Rc<RefCell<Echo>>,
    on_event: OnEvent,
    commands: OnCommand,
    secure_entry: SecureEntry,
    _events: Subscription,
}

/// `TextField(prompt, text:)`. `font`: the family, the size and the line height of its text; the rest of `Typing`
/// is the field's own.
pub fn text_field(
    style: TextFieldStyle,
    text: &str,
    placeholder: Option<&str>,
    font: impl Into<Typing>,
    window: &mut Window,
    cx: &mut App,
    on_event: impl Fn(TextFieldEvent, &mut Window, &mut App) + 'static,
) -> TextField {
    make_field(style, false, text, placeholder, font.into(), window, cx, Rc::new(on_event))
}

/// `SecureField(prompt, text:)`: dots, no copy, nothing told to VoiceOver, and secure keyboard entry
/// (no other program sees the keys) while it has the keyboard.
pub fn secure_field(
    style: TextFieldStyle,
    text: &str,
    placeholder: Option<&str>,
    font: impl Into<Typing>,
    window: &mut Window,
    cx: &mut App,
    on_event: impl Fn(TextFieldEvent, &mut Window, &mut App) + 'static,
) -> TextField {
    make_field(style, true, text, placeholder, font.into(), window, cx, Rc::new(on_event))
}

#[allow(clippy::too_many_arguments)]
fn make_field(
    style: TextFieldStyle,
    secret: bool,
    text: &str,
    placeholder: Option<&str>,
    font: Typing,
    window: &mut Window,
    cx: &mut App,
    on_event: OnEvent,
) -> TextField {
    let common = Common::new(window);
    let (text, placeholder) = (one_line(text), placeholder.unwrap_or_default().to_string());
    let state = cx.new(|cx| {
        InputState::new(window, cx).masked(secret).placeholder(placeholder).default_value(text)
    });
    let echo: Rc<RefCell<Echo>> = Rc::default();
    let events = {
        let (handle, echo, on_event) = (common.window, echo.clone(), on_event.clone());
        window.subscribe(&state, cx, move |state, event: &InputEvent, window, cx| {
            let (told, on_event) = (echo.clone(), on_event.clone());
            match event {
                InputEvent::Change => later(handle, cx, move |window, cx| {
                    let text = state.read(cx).value().to_string();
                    told.borrow_mut().tell(&text);
                    on_event(TextFieldEvent::Changed(text), window, cx);
                }),
                // Another app that comes to the front does not end the editing.
                InputEvent::Blur if !state.focus_handle(cx).is_focused(window) => later(handle, cx, move |window, cx| {
                    let text = state.read(cx).value().to_string();
                    on_event(TextFieldEvent::EditingEnded(text), window, cx);
                }),
                _ => {}
            }
        })
    };
    let selects = state.downgrade();
    register_stop(&state.focus_handle(cx), common.enabled.clone(), move |window, cx| {
        let _ = selects.update(cx, |state, cx| {
            // The insertion point starts to blink with this call, not with the focus alone.
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    });
    let align = if style == TextFieldStyle::FormRow { TextAlign::Right } else { TextAlign::Left };
    TextField {
        common,
        state,
        style,
        typing: RefCell::new(Typing { align, secret, ..font }),
        width: Cell::new(100.0),
        echo,
        on_event,
        commands: OnCommand::default(),
        secure_entry: SecureEntry::default(),
        _events: events,
    }
}

/// A field of one line shows a line break as a space.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

impl TextField {
    pub fn text(&self, cx: &App) -> String {
        self.state.read(cx).value().to_string()
    }

    /// Puts a text in the field; nothing is reported, and what was typed cannot be undone after it.
    pub fn set_text(&self, text: &str, window: &mut Window, cx: &mut App) {
        let text = one_line(text);
        *self.echo.borrow_mut() = Echo { model: Some(text.clone()), told: VecDeque::new() };
        if self.text(cx) != text {
            self.state.update(cx, |state, cx| state.set_value(text, window, cx));
        }
    }

    /// Brings the field in step with the model's text, in every `render`: a text that is only behind
    /// what the user types is not put back.
    pub fn follow(&self, text: &str, window: &mut Window, cx: &mut App) {
        let shown = self.text(cx);
        if self.echo.borrow_mut().takes(&one_line(text), &shown) {
            self.set_text(text, window, cx);
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.common.enabled.set(enabled);
    }

    pub fn is_enabled(&self) -> bool {
        self.common.enabled.get()
    }

    pub fn set_width(&self, width: f32) {
        self.width.set(width);
    }

    pub fn set_tooltip(&self, text: Option<&str>) {
        self.common.set_tooltip(text);
    }

    /// What VoiceOver reads; without it the placeholder.
    pub fn set_name(&self, name: &str) {
        self.typing.borrow_mut().said = Some(name.to_string().into());
    }

    /// `.multilineTextAlignment(.trailing)`.
    pub fn align_trailing(&self) {
        self.typing.borrow_mut().align = TextAlign::Right;
    }

    /// Runs `handler` for Return and Escape, besides the field's own events.
    pub fn on_command(&self, handler: impl Fn(FieldCommand, &mut Window, &mut App) + 'static) {
        *self.commands.borrow_mut() = Some(Rc::new(handler));
    }

    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.state.focus_handle(cx)
    }

    pub fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.focus_handle(cx).is_focused(window)
    }

    /// Gives the field the keyboard, its text selected.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    }

    /// The editing engine, for probes and tests.
    pub fn state(&self) -> &Entity<InputState> {
        &self.state
    }

    /// The width given, and the height of the frame or of the line.
    pub fn layout_size(&self) -> (f32, f32) {
        let height = if self.style == TextFieldStyle::RoundedBorder { CONTROL_HEIGHT } else { self.typing.borrow().line };
        (self.width.get(), height)
    }

    pub fn element(&self, window: &mut Window, cx: &mut App) -> Div {
        let (width, height) = self.layout_size();
        let ink = control_ink(window);
        let focused = self.is_focused(window, cx);
        if focused {
            make_findable(window, cx);
        }
        let enabled = self.is_enabled();
        let mut typing = Typing { able: enabled, ..self.typing.borrow().clone() };
        // A trailing text that is longer than its room starts at the leading edge, as AppKit's
        // does. The kit shifts such a text to the right by what does not fit.
        let room = if self.style == TextFieldStyle::RoundedBorder { width - 2.0 * controls::FIELD_ROOM } else { width };
        if typing.align == TextAlign::Right && controls::words_width(&self.text(cx), typing.size, window) > room - 1.0 {
            typing.align = TextAlign::Left;
        }
        self.secure_entry.set(typing.secret && focused && enabled && window.is_window_active());
        let typed = controls::typing(&self.state, typing, &ink, cx);
        let field = match self.style {
            TextFieldStyle::RoundedBorder => controls::field_frame(focused && ink.active && enabled, &ink).size_full().px(px(controls::FIELD_ROOM)).child(typed),
            TextFieldStyle::FormRow | TextFieldStyle::Plain => div().size_full().child(typed),
        };
        let tip = self.common.tip(window, cx);
        let (handle, state, on_event, commands) = (self.common.window, self.state.clone(), self.on_event.clone(), self.commands.clone());
        let for_escape = self.commands.clone();
        div().relative().flex_none().w(px(width)).h(px(height)).child(
            div()
                .id(self.common.id.clone())
                .relative()
                .size_full()
                // Before the engine, which would pass Return on to the window's own keys.
                .capture_action(move |key: &Enter, _, cx| {
                    if !key.secondary {
                        cx.stop_propagation();
                        submit(handle, &state, &on_event, &commands, cx);
                    }
                })
                .capture_action(move |_: &Escape, _, cx| {
                    if let Some(command) = for_escape.borrow().clone() {
                        cx.stop_propagation();
                        later(handle, cx, move |window, cx| command(FieldCommand::Escape, window, cx));
                    }
                })
                .child(field)
                .children(tip),
        )
    }
}

/// What Return does in a field.
fn submit(handle: gpui_kit::AnyWindowHandle, state: &Entity<InputState>, on_event: &OnEvent, commands: &OnCommand, cx: &mut App) {
    let (state, on_event, command) = (state.clone(), on_event.clone(), commands.borrow().clone());
    later(handle, cx, move |window, cx| {
        let text = state.read(cx).value().to_string();
        if let Some(command) = command {
            command(FieldCommand::Return, window, cx);
        }
        on_event(TextFieldEvent::Submitted(text), window, cx);
        // What the submission made of the text (it may have cleared it).
        let text = state.read(cx).value().to_string();
        on_event(TextFieldEvent::EditingEnded(text), window, cx);
        state.update(cx, |state, cx| state.select_all(window, cx));
    });
}

// MARK: Secure keyboard entry

#[cfg(target_os = "macos")]
#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn EnableSecureEventInput() -> i32;
    fn DisableSecureEventInput() -> i32;
}

/// `NSSecureTextField` turns secure keyboard entry on while it has the keyboard. The system counts
/// the calls: each one that turns it on is taken back exactly once, also when the field goes away.
#[derive(Default)]
struct SecureEntry(Cell<bool>);

impl SecureEntry {
    fn set(&self, on: bool) {
        if self.0.replace(on) != on {
            // Secure keyboard entry is the Mac's: elsewhere a password's field has none.
            // SAFETY: two functions without arguments, called on the main thread.
            #[cfg(target_os = "macos")]
            unsafe {
                if on { EnableSecureEventInput() } else { DisableSecureEventInput() };
            }
        }
    }
}

impl Drop for SecureEntry {
    fn drop(&mut self) {
        self.set(false);
    }
}

// MARK: Several lines

/// What a text of several lines is kept in.
struct TextArea {
    common: Common,
    state: Entity<TextareaState>,
    typing: Typing,
    echo: Rc<RefCell<Echo>>,
    _events: Subscription,
}

impl TextArea {
    fn new(
        text: &str,
        typing: Typing,
        window: &mut Window,
        cx: &mut App,
        set_up: impl FnOnce(TextareaState) -> TextareaState,
        on_change: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Self {
        let common = Common::new(window);
        let text: SharedString = text.to_string().into();
        let state = cx.new(|cx| set_up(TextareaState::new(window, cx)).default_value(text));
        let echo: Rc<RefCell<Echo>> = Rc::default();
        let events = {
            let (handle, echo, on_change) = (common.window, echo.clone(), Rc::new(on_change));
            window.subscribe(&state, cx, move |state, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let (told, on_change) = (echo.clone(), on_change.clone());
                    later(handle, cx, move |window, cx| {
                        let text = state.read(cx).value().to_string();
                        told.borrow_mut().tell(&text);
                        on_change(text, window, cx);
                    });
                }
            })
        };
        TextArea { common, state, typing, echo, _events: events }
    }

    fn text(&self, cx: &App) -> String {
        self.state.read(cx).value().to_string()
    }

    fn set_text(&self, text: &str, window: &mut Window, cx: &mut App) {
        *self.echo.borrow_mut() = Echo { model: Some(text.to_string()), told: VecDeque::new() };
        if self.text(cx) != text {
            self.state.update(cx, |state, cx| state.set_value(text.to_string(), window, cx));
        }
    }

    fn follow(&self, text: &str, window: &mut Window, cx: &mut App) {
        let shown = self.text(cx);
        if self.echo.borrow_mut().takes(text, &shown) {
            self.set_text(text, window, cx);
        }
    }

    fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.state.focus_handle(cx).is_focused(window)
    }
}

/// `TextField(prompt, text:, axis: .vertical).textFieldStyle(.plain)`: a field that wraps and grows.
/// Return submits, Option-Return makes a new line.
pub struct GrowingField {
    area: TextArea,
    on_event: OnEvent,
}

pub fn growing_field(
    placeholder: &str,
    font: impl Into<Typing>,
    lines: usize,
    window: &mut Window,
    cx: &mut App,
    on_event: impl Fn(TextFieldEvent, &mut Window, &mut App) + 'static,
) -> GrowingField {
    let on_event: OnEvent = Rc::new(on_event);
    let changed = on_event.clone();
    let placeholder = placeholder.to_string();
    let area = TextArea::new(
        "",
        font.into(),
        window,
        cx,
        |state| state.auto_grow(1, lines).submit_on_enter(true).placeholder(placeholder),
        move |text, window, cx| changed(TextFieldEvent::Changed(text), window, cx),
    );
    let selects = area.state.downgrade();
    register_stop(&area.state.focus_handle(cx), area.common.enabled.clone(), move |window, cx| {
        let _ = selects.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    });
    GrowingField { area, on_event }
}

impl GrowingField {
    pub fn text(&self, cx: &App) -> String {
        self.area.text(cx)
    }

    pub fn set_text(&self, text: &str, window: &mut Window, cx: &mut App) {
        self.area.set_text(text, window, cx);
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.area.common.enabled.set(enabled);
    }

    pub fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.area.is_focused(window, cx)
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.area.state.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    }

    pub fn state(&self) -> &Entity<TextareaState> {
        &self.area.state
    }

    /// The height of its text now, for at most `lines` lines.
    pub fn height(&self, lines: usize, cx: &App) -> f32 {
        let count = self.area.state.read(cx).display_map().wrap_row_count();
        count.clamp(1, lines) as f32 * self.area.typing.line
    }

    pub fn element(&self, width: f32, height: f32, window: &mut Window, cx: &mut App) -> Div {
        if self.is_focused(window, cx) {
            make_findable(window, cx);
        }
        let typing = Typing { able: self.area.common.enabled.get(), ..self.area.typing.clone() };
        let typed = controls::typing(&self.area.state, typing, &control_ink(window), cx);
        let (handle, state, on_event) = (self.area.common.window, self.area.state.clone(), self.on_event.clone());
        let for_break = self.area.state.clone();
        div().relative().flex_none().w(px(width)).h(px(height)).child(
            div()
                .id(self.area.common.id.clone())
                .size_full()
                .key_context(GROWING_KEY_CONTEXT)
                .capture_action(move |key: &Enter, _, cx| {
                    if !key.secondary {
                        cx.stop_propagation();
                        let (state, on_event) = (state.clone(), on_event.clone());
                        later(handle, cx, move |window, cx| {
                            let text = state.read(cx).value().to_string();
                            on_event(TextFieldEvent::Submitted(text), window, cx);
                        });
                    }
                })
                .on_action(move |_: &InsertLineBreak, window, cx| for_break.update(cx, |state, cx| state.replace("\n", window, cx)))
                // The engine would write a tab.
                .capture_action(|_: &IndentInline, window, cx| {
                    cx.stop_propagation();
                    focus_next_control(window, cx);
                })
                .capture_action(|_: &OutdentInline, window, cx| {
                    cx.stop_propagation();
                    focus_prev_control(window, cx);
                })
                .child(typed),
        )
    }
}

/// `TextEditor`: several lines that scroll, in the library's frame.
pub struct TextEditor(TextArea);

pub fn text_editor(text: &str, font: impl Into<Typing>, window: &mut Window, cx: &mut App, on_change: impl Fn(String, &mut Window, &mut App) + 'static) -> TextEditor {
    let typing = Typing { room: controls::editor_room(), ..font.into() };
    // Tab writes a tab, as in a `TextEditor`.
    let area = TextArea::new(text, typing, window, cx, |state| state.indent_with_tab(false), on_change);
    register_stop(&area.state.focus_handle(cx), area.common.enabled.clone(), |_, _| {});
    TextEditor(area)
}

impl TextEditor {
    pub fn text(&self, cx: &App) -> String {
        self.0.text(cx)
    }

    pub fn set_text(&self, text: &str, window: &mut Window, cx: &mut App) {
        self.0.set_text(text, window, cx);
    }

    /// See [`TextField::follow`].
    pub fn follow(&self, text: &str, window: &mut Window, cx: &mut App) {
        self.0.follow(text, window, cx);
    }

    pub fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.0.is_focused(window, cx)
    }

    pub fn state(&self) -> &Entity<TextareaState> {
        &self.0.state
    }

    /// The editor in its frame, `width` by `height` points.
    pub fn element(&self, width: f32, height: f32, window: &mut Window, cx: &mut App) -> Div {
        let ink = control_ink(window);
        if self.is_focused(window, cx) {
            make_findable(window, cx);
        }
        let focused = self.is_focused(window, cx) && ink.active;
        let typed = controls::typing(&self.0.state, self.0.typing.clone(), &ink, cx);
        div().relative().flex_none().w(px(width)).h(px(height)).child(
            div()
                .id(self.0.common.id.clone())
                .size_full()
                .capture_action(|_: &OutdentInline, window, cx| {
                    cx.stop_propagation();
                    focus_prev_control(window, cx);
                })
                .child(controls::area_frame(focused, &ink).size_full().child(typed)),
        )
    }
}

// MARK: For probes and tests

/// Gives `text` to what has the keyboard, as the input method does (`insertText:replacementRange:`
/// of the window's `NSTextInputClient`), once GPUI is not in use.
#[cfg(target_os = "macos")]
#[doc(hidden)]
pub fn probe_insert_text(text: &str, window: &Window) {
    input_client(window, text, |client, text| {
        let nowhere = objc2_foundation::NSRange::new(objc2_foundation::NSNotFound as usize, 0);
        let _: () = unsafe { objc2::msg_send![client, insertText: text, replacementRange: nowhere] };
    });
}

/// Presses a key as GPUI gets it from the window ("enter", "escape", "tab", "cmd-z"), on a later turn.
#[doc(hidden)]
pub fn probe_key(key: &'static str, window: &Window, cx: &mut App) {
    let key = gpui_kit::Keystroke::parse(key).expect("a key");
    later(window.window_handle(), cx, move |window, cx| {
        window.dispatch_keystroke(key, cx);
    });
}

/// Gives `text` as the marked text of a composition that goes on (a dead key, an input method).
#[cfg(target_os = "macos")]
#[doc(hidden)]
pub fn probe_mark_text(text: &str, window: &Window) {
    input_client(window, text, |client, text| {
        let nowhere = objc2_foundation::NSRange::new(objc2_foundation::NSNotFound as usize, 0);
        let end = objc2_foundation::NSRange::new(text.length(), 0);
        let _: () = unsafe { objc2::msg_send![client, setMarkedText: text, selectedRange: end, replacementRange: nowhere] };
    });
}

#[cfg(target_os = "macos")]
fn input_client(window: &Window, text: &str, call: impl FnOnce(&objc2_app_kit::NSView, &objc2_foundation::NSString) + 'static) {
    let Some(view) = crate::appkit::ns_view(window) else { return };
    let text = objc2_foundation::NSString::from_str(text);
    crate::appkit::after_delay_in_common_modes(0.0, move || call(&view, &text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_is_only_behind_the_typing_is_not_put_back() {
        let mut echo = Echo::default();
        // The model starts with what the field shows.
        assert!(!echo.takes("", ""));
        // "a" and "b" are typed; the model still says "", also before it is told.
        assert!(!echo.takes("", "a"));
        echo.tell("a");
        assert!(!echo.takes("", "a"));
        echo.tell("ab");
        assert!(!echo.takes("", "ab"));
        // The model comes to "a" while the field shows "ab".
        assert!(!echo.takes("a", "ab"));
        assert!(!echo.takes("ab", "ab"));
        // A change from elsewhere is taken, also while the user edits.
        assert!(echo.takes("stt-rt-v6", "ab"));
        // The model writes a typed text differently: that is a change from elsewhere too.
        let mut echo = Echo::default();
        assert!(!echo.takes("fr", "fr"));
        echo.tell("fr,d");
        assert!(echo.takes("fr, d", "fr,d"));
    }

    #[test]
    fn a_model_that_refuses_a_text_puts_its_own_back_only_when_it_changes() {
        let mut echo = Echo::default();
        assert!(!echo.takes("5", "5"));
        // Cleared by the model after it took the text (a submitted word).
        echo.tell("Kubernetes");
        assert!(!echo.takes("Kubernetes", "Kubernetes"));
        assert!(echo.takes("", "Kubernetes"));
    }
}
