//! Controls and pieces of a macOS-looking application drawn with GPUI (gpui-kit), shared by the applications of
//! `~/worktrail`. Nothing here knows an application: what differs between them (their own symbols, their measured
//! colours, their texts) is given by the caller.
//!
//! - `looks`: the system font's sizes and the system's colours for the appearance in use.
//! - `symbols`: SF Symbols drawn by AppKit while the program runs, Lucide's icons elsewhere; the accent colour.
//! - `icons`: the icon assets of a program.
//! - `menu`, `chrome`: the system's own menus (`Entry`, `show_menu`, `show_picker`), hairlines, the title bar's
//!   glass and its buttons.
//! - `hint`: the word about a control, shown beside the pointer.
//! - `testing` (feature `test-support`): what a test reads of a window and of the menu last asked for.

pub mod chrome;
pub mod hint;
pub mod icons;
pub mod looks;
pub mod menu;
pub mod symbols;
#[cfg(feature = "test-support")]
pub mod testing;

/// A div with an id that the tests can find (`.test_support()`): `Stateful<Div>` itself in an application, the
/// observing wrapper around it when the tests are built. A function that returns such a div names this type, so
/// that both builds compile; nothing is drawn differently.
pub type Seen = gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>>;
