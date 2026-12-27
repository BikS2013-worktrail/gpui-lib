//! The application's type, as the Swift app's: the system font at macOS's sizes. The base is 13 points (SwiftUI's
//! `.body`), and the kit's sizes follow it, since they are counted from the base (rems): `text_xs` ≈ 10 (`.caption`),
//! `text_sm` ≈ 11.4 (`.subheadline`, `.callout`), `text_lg` ≈ 14.6 (`.title3`), `text_xl` ≈ 16.3 (`.title2`). Code
//! is Menlo at 12 (`.callout` monospaced).

use gpui_kit::component::theme::Theme;
use gpui_kit::*;

/// SwiftUI's `.body` on macOS.
pub const BODY: f32 = 13.;
/// SwiftUI's `.callout`, monospaced.
pub const MONO: f32 = 12.;

/// The system font's medium weight. Core Text gives it the weight 0.23, which font-kit reads as 530; asked for 500,
/// the matching takes the regular font instead (400 is tried before anything above 500), so `FontWeight::MEDIUM`
/// draws regular text.
pub const MEDIUM: gpui_kit::FontWeight = gpui_kit::FontWeight(530.);

/// Sets the sizes now and again whenever the theme is made anew (a change of the system's appearance sets the kit's
/// own sizes back).
pub fn init(cx: &mut App) {
    apply(cx);
    cx.observe_global::<Theme>(apply).detach();
}

fn apply(cx: &mut App) {
    let theme = Theme::global(cx);
    if theme.font_size == px(BODY) && theme.mono_font_size == px(MONO) && theme.font_family.as_ref() == ".SystemUIFont" {
        return;
    }
    let theme = Theme::global_mut(cx);
    theme.font_size = px(BODY);
    theme.mono_font_size = px(MONO);
    theme.font_family = ".SystemUIFont".into();
}

/// The system's colours as SwiftUI names them, for the appearance in use (the theme says which): `.primary`,
/// `.secondary`, `.tertiary`, `.quaternary`, the separator. Counted from the label colour as AppKit does, so that
/// they are right in light and in dark.
pub mod system {
    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::*;

    fn ink(cx: &App) -> Hsla {
        if cx.theme().is_dark() { white() } else { black() }
    }

    /// `labelColor`: `.primary`.
    pub fn label(cx: &App) -> Hsla {
        ink(cx).opacity(0.85)
    }

    /// `secondaryLabelColor`: `.secondary`.
    pub fn secondary(cx: &App) -> Hsla {
        ink(cx).opacity(if cx.theme().is_dark() { 0.55 } else { 0.5 })
    }

    /// `tertiaryLabelColor`: `.tertiary`.
    pub fn tertiary(cx: &App) -> Hsla {
        ink(cx).opacity(if cx.theme().is_dark() { 0.25 } else { 0.26 })
    }

    /// `quaternaryLabelColor`: `.quaternary` (the fill of a small capsule).
    pub fn quaternary(cx: &App) -> Hsla {
        ink(cx).opacity(0.1)
    }

    /// `separatorColor`.
    pub fn separator(cx: &App) -> Hsla {
        ink(cx).opacity(0.1)
    }

    /// The window's own background: white in light, the system's dark grey in dark.
    pub fn window(cx: &App) -> Hsla {
        if cx.theme().is_dark() { rgb(0x1e1e1e).into() } else { white() }
    }

    /// The fill of a glass button or capsule of the title bar, over what is under it.
    pub fn glass(cx: &App) -> Hsla {
        if cx.theme().is_dark() { white().opacity(0.08) } else { white().opacity(0.55) }
    }

    /// The hairline around a glass button or capsule.
    pub fn glass_edge(cx: &App) -> Hsla {
        ink(cx).opacity(if cx.theme().is_dark() { 0.2 } else { 0.12 })
    }
}
