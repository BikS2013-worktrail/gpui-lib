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
//! - `controls`: the controls, one of each, in the look of macOS 26: buttons, fields, check box, switch, pop-up,
//!   segmented, a form's section, a sheet's card and list, the alert.
//! - `kept`: the controls as objects a window keeps, for an application with models: value, change told later, tool
//!   tip, menu, `Tab`, Accessibility. `appkit`: the calls of AppKit under them.
//! - `sheet`, `form`, `kit`: the same controls under the names Trail's sheets, Trail's Settings pages and Fixer's
//!   screens call them by.
//! - `borderless`: a button of any content without a frame, and a pop-up of words and arrows alone.
//! - `long_list`: a column of thousands of rows of any height, and scrolling to a row; `source_list`: a sidebar's list
//!   with sections, several selected rows and the keyboard.
//! - `scroll_area`: a scroll view with the scroller the system prefers; `legacy_scroller`: the one that is always shown,
//!   beside a long list.
//! - `panels` (macOS): the system's alert and open panel, Finder and the pasteboard; `toolbar` (macOS): the system's
//!   unified toolbar.
//! - `testing` (feature `test-support`): what a test reads of a window and of the menu last asked for.

#[cfg(target_os = "macos")]
pub mod appkit;
pub mod borderless;
pub mod chrome;
pub mod controls;
pub mod form;
pub mod hint;
pub mod icons;
pub mod kept;
pub mod kit;
pub mod legacy_scroller;
pub mod long_list;
pub mod looks;
pub mod menu;
#[cfg(target_os = "macos")]
pub mod panels;
pub mod scroll_area;
pub mod sheet;
pub mod source_list;
pub mod symbols;
#[cfg(feature = "test-support")]
pub mod testing;
#[cfg(target_os = "macos")]
pub mod toolbar;

/// A div with an id that the tests can find (`.test_support()`): `Stateful<Div>` itself in an application, the
/// observing wrapper around it when the tests are built. A function that returns such a div names this type, so
/// that both builds compile; nothing is drawn differently.
pub type Seen = gpui_kit::base::ObservedElement<gpui_kit::Stateful<gpui_kit::Div>>;
