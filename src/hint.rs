//! The app's own word about a control, shown beside the pointer when it rests on the control (`HintPanel` and
//! `HintLabel` of the Swift app's Hint.swift): sooner than the system's help, and drawn the same everywhere.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use std::time::Duration;

/// How long the pointer rests before the hint is shown (`asyncAfter(deadline: .now() + 0.45)`).
pub const DELAY: Duration = Duration::from_millis(450);
/// The widest a hint is drawn; longer words go on in more lines (`.frame(maxWidth: 340)`).
pub const WIDEST: f32 = 340.;
/// How far right of and below the pointer the label begins: the panel is put at 12 and 16 points, and its label is
/// 2 points inside it.
pub const RIGHT: f32 = 14.;
pub const BELOW: f32 = 18.;

/// The label beside the pointer.
pub struct Hint(pub SharedString);

impl Render for Hint {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        // The window puts a tooltip one point right of and below the pointer.
        div().pl(px(RIGHT - 1.)).pt(px(BELOW - 1.)).pr(px(2.)).pb(px(2.)).child(
            div()
                .id("hint-label")
                .test_support()
                .aria_label(self.0.clone())
                .max_w(px(WIDEST))
                .px(px(9.))
                .py(px(5.))
                .rounded(px(7.))
                .border_1()
                .border_color(if dark { hsla(0., 0., 1., 0.14) } else { hsla(0., 0., 0., 0.1) })
                .bg(if dark { rgb(0x2b2b2b) } else { rgb(0xf4f4f4) })
                .shadow_md()
                .text_size(px(12.))
                .line_height(px(15.))
                .text_color(if dark { hsla(0., 0., 1., 0.85) } else { hsla(0., 0., 0., 0.85) })
                .child(self.0.clone()),
        )
    }
}

/// The view of a hint, for an element's `tooltip`.
pub fn build(text: impl Into<SharedString>, _: &mut Window, cx: &mut App) -> AnyView {
    let text: SharedString = text.into();
    cx.new(|_| Hint(text)).into()
}

/// Gives an element its hint: nothing for no words.
pub fn hint<E: StatefulInteractiveElement>(element: E, text: impl Into<SharedString>) -> E {
    let text: SharedString = text.into();
    if text.is_empty() {
        return element;
    }
    element.tooltip(move |window, cx| build(text.clone(), window, cx)).tooltip_show_delay(DELAY)
}

/// A child that covers its parent and carries the parent's hint: for a control that takes no tooltip of the app's
/// own drawing (a button of the kit). It hears no click: the parent does.
pub fn over(id: impl Into<gpui_kit::ElementId>, text: impl Into<SharedString>) -> impl IntoElement {
    hint(div().id(id).absolute().top_0().left_0().size_full(), text)
}
