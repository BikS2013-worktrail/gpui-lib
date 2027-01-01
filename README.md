# gpui-lib

Controls and pieces of a macOS-looking application drawn with GPUI (gpui-kit), shared by the applications of
`~/worktrail`. Started on 2026-12-27 from what Trail and Fixer each kept a copy of.

| Module | What it gives |
|---|---|
| `looks` | The system font at macOS's sizes (`init`), the system's colours for the appearance in use (`system::label`, `secondary`, `tertiary`, `quaternary`, `separator`, `window`, `glass`, `glass_edge`) |
| `symbols` | SF Symbols drawn by AppKit while the program runs, Lucide's icons elsewhere (`Symbol`, `sf`, `framed`, `symbol`); for a symbol the controls take by name alone, the application's table of icons, given once (`stand_ins_by_name`, `named`); the accent colour; Finder's icon of a kind of file; whether scroll bars are always shown |
| `icons` | A program's icon assets (`AppAssets`), a small icon, the icon of a file by its kind |
| `menu`, `chrome` | The system's own `NSMenu` from `Entry` lines (`show_menu`, `show_small_menu`, `show_picker`, `show_menu_on`), kept for a test to read (`menu::Asked`); hairline borders; the title bar's glass and its buttons; a page's button |
| `hint` | The word about a control, beside the pointer after 450 ms |
| `controls` | The controls, one of each, in the look of macOS 26: push button (plain, default, small, tinted, destructive), link, icon button, text field (24 high; 26 in a window's page), editor, check box, switch, pop-up button, segmented control, a grouped form's header and box, a sheet's list with rows and scroll bar, the sheet's card and the alert's with its capsule buttons. For windows laid out by measured places also each control of a given width and state (`push_button`, `menu_button`, `switch_of`, `check`, `segments`, `stepper_of`, `progress`, `turning`, `scroll_bar`, `thin_bar`, `typing`, the box `group_shell`; since 2026-12-29 `slider`, `mini_switch`, `symbol_segments`, `row_popup`, `progress_across`, `progress_sweep`, `progress_ring`, `turning_of`, `capsule_search_frame`, `popover_card` with `popover_over`), with functions and constants for the sizes (`push_size`, `menu_button_size`, `segment_width`, `words_width`, `HEIGHT`, `SWITCH`, …). `Ink` gives the colours, light or dark, and knows the key window (`ink_of` asks no theme; `Ink::clear` gives them see-through, for a ground that is not the page's own). A function ending in `_shell` gives a control without what it holds. **A change of a control is made here.** |
| `kept` | The controls as objects that a window keeps, for an application with models: buttons, switch, check box, pop-up (with the system's menu), segmented, stepper, text field, secure field, growing field, editor, scroll bars, the plain button (a label of any content that can be pressed: `PlainButton`), and on macOS only text that can be selected and copied (`native_selectable_text`) and the system's popover with GPUI content (`Popover`). A change is told one turn later; a field follows its model without losing what is typed; `Tab` passes over what is disabled; the system's tool tip (`help`); a drawn field is found through Accessibility. `init` once at start. On Windows too since 2026-12-27 (the menu is Windows' own there, the tool tip the drawn hint): `docs/plans/plan-002-kept-without-macos.md` |
| `long_list` | A column of thousands of rows of any height, of which only those near the view are built (`lazy_list`, `LazyListState`), and scrolling to a row at once or in an animation, also in a column that is laid out whole (`scroll_to_item`) |
| `source_list` | A sidebar's list: sections, one or several rows selected (click, command, shift, arrows, command-A), delete, double click, menu of the right button (`SidebarList`, `ListState`); what a row shows is the caller's |
| `borderless` | A button of any content without a frame (`borderless`: secondary, darker while held, paler when it is off), and a pop-up of words and arrows alone (`BorderlessPicker`) |
| `scroll_area`, `legacy_scroller` | A scroll view with the scroller the system prefers, over the content or beside it; the one beside a long list |
| `panels` | The system's alert (`Alert`, as a sheet or modal) and open panel (`OpenPanel`), "Show in Finder" and opening a file (both after the callback that asks for them: `after_callback`), the pasteboard. macOS only |
| `toolbar` | The system's unified `NSToolbar` on a GPUI window, its buttons sending GPUI actions (`install_toolbar`). macOS only |
| `appkit` | The calls of AppKit under them: GPUI's `NSView`, a rectangle in its coordinates, a call that runs also while a menu is open; the `NSWindow` of a window (`ns_window`), an AppKit view in one (`native_view`), a window without a ground (`open_clear_window`), windows that never take the keyboard (`restrict`, `never_key_with_key_look`). macOS only |
| `sheet` | The look of macOS 26, in a sheet: the sheet's card and the alert's (`sheet`, `alert`, `alert_side`, `over`, `shade`), push buttons (`button`, `small_button`, `answer`), `field`, `editor`, `checkbox`, `popup`, `segmented`, a list with its rows, section headers and scroll bar, the empty and the reading states; its colours (`Ink`, by whether the window is the key one) and SwiftUI's text sizes (`text`, `line`) |
| `form` | The look of macOS 26, in a window's pages (a grouped form): `button`, `default_button`, `danger_button`, `link`, `icon_button`, `field`, `plain_field`, `switch`, `checkbox`, `header`, `group`, `label`, `unavailable`, the scroll bar; its colours (`Look`) |
| `kit` | The same look under the names Fixer's screens call (since 2026-12-27; until then the look before macOS 26): `push`, `push_text`, `push_small`, `prominent`, `switch`, `checkbox`, `popup`, `pulldown`, `flat_popup`, `segmented`, `field`, `bare_field`, `group`, `row`, `heading`, `label`, `capsule`, `divider`, the sheet's card, the alert's and the confirmation's (`shade`, `sheet_card`, `alert_card`, `confirm_card`, `field_card`), the system's colours by SwiftUI's names (`color`), and `Splits`, the dragged lines between panes |
| `testing` (feature `test-support`) | What a window's last frame drew, the lines of the menu last asked for and the action of one of them |

The look of macOS 26 is the base (the user's decision of 2026-12-27), and there is one control of each kind, in
`controls`. `sheet`, `form` and `kit` are the names Trail's sheets, Trail's Settings pages and Fixer's screens call
them by: they hand `controls` on and hold only what is one application's (`Issues - Pending Items.md` says what is
open). `cargo run --example controls`
shows the three side by side. `docs/design/controls-comparison.html` compares them in pictures (light and dark) and in
measurements; its pictures are taken from `cargo run --example compare -- <controls|cards> <light|dark>`.

An application keeps what is its own: its table of symbols (constants of `symbols::Symbol`), the colours measured in its
own pictures, its texts.

## Use

```toml
gpui-lib = { path = "../../gpui-lib" }
```

The application and the library must stand on the same GPUI: the library pins `gpui-kit = "=1.1.0"`, as Trail and Fixer do.
An upgrade of the kit is made in the library and in every application together.

```rust
gpui_kit::application().with_assets(gpui_lib::icons::AppAssets).run(|cx| {
    gpui_kit::init(cx);
    gpui_lib::looks::init(cx);
    // Only for an application whose right-click menus are the system's context menu:
    // gpui_lib::menu::context_menus_at_click(cx);
});
```

## Build and test

The folder is on a shared volume, where cargo cannot build: `.cargo/config.toml` (this machine only, not in version
control) names the target folder, `~/Library/Caches/gpui-lib/target`. Run cargo from this folder, so that the file is read.

- `cargo build && cargo test`: 30 tests on 2026-12-29 (`tests/lists.rs`, 2: the lists, the popover, the borderless button; 5 beside `source_list.rs`, `scroll_area.rs` and `legacy_scroller.rs`; `tests/kept.rs`, 5, and 2 beside `kept/fields.rs`: the kept controls; `tests/pieces.rs`, 6: the pieces drawn in a window without a screen;
  `tests/controls.rs`, 10: the controls, their sizes and what they hear).
- `GPUI_LIB_ON_SCREEN=1 cargo test --test on_screen`: the selectable text, the popover and `panels::after_callback` in a real window, for about four
  seconds; without the variable it says that it was skipped.
- `cargo run --example gallery`: a window with every piece, for looking at them.

## Licence

MIT (`LICENSE`).
