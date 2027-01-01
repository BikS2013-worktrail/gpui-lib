# Issues - Pending Items

## Pending

- **"Show in Finder" and opening a file could end an application; corrected here on 2027-01-02.** `panels::show_in_finder` and `open_path`
  called `NSWorkspace` inside the click, while GPUI is borrowed; the system turns the run loop there, and a timer of GPUI (the
  blinking cursor) borrowed it again: "RefCell already borrowed", abort (seen in rs-agent-1-ui on 2027-01-01). Both now wait for
  the callback to return (`panels::after_callback`, the main operation queue); `open_path` gives no answer any more, which nobody read.
  `tests/on_screen.rs` shows the fault the old way (`GPUI_LIB_INSIDE=1`) and its absence. Trail's own
  copy of the call (`Trail/app/src/trash.rs`, `mac::reveal`) goes through `after_callback` too.

- **What untype studio 2 needed and the library lacked** (2026-12-29, the user's request that missing controls be added
  here, for every application): in `controls` the slider, the mini switch, a segmented control of symbols, a form row's
  pop-up, progress across a row / without an end / as a ring, a spinner of any size, a sidebar's search capsule and a
  drawn popover with its arrow; the modules `long_list`, `source_list`, `scroll_area`, `legacy_scroller`, `borderless`,
  `panels` and `toolbar`; in `kept::menu` `MenuAnchor::OwnContext` (a context menu without the lines AppKit adds), `Menu::font_size`
  and `Menu::is_empty`. Nothing that was there draws or does anything else: `turning` is now `turning_of(16)`. Trail and
  Fixer and Untype-2 compile unchanged; untype-w2 was not built against it. Open: **not built on Windows** (`panels`
  and `toolbar` are macOS only; the rest uses GPUI alone and `symbols::legacy_scrollers`); the slider takes no keyboard;
  the pace of `progress_sweep` is not measured; `source_list` lays every row out (for long lists, `long_list`); `panels`,
  `toolbar` and `MenuAnchor::OwnContext` have no test (they need the screen and a person). **For the user to decide**:
  the rule is one control of each kind, and there are now three drawings of a scroll bar: `controls::scroll_bar` (15
  wide), the one of `scroll_area`, `legacy_scroller` and `source_list` (17, measured on SwiftUI), and the kit's thin one
  in `long_list`; and two pop-ups without a frame, `plain_pulldown` and `borderless::BorderlessPicker`.

- **Three more pieces came from Untype-2 on 2026-12-29** (the user's request): `kept::PlainButton` (every system), and for
  macOS only `kept::native_selectable_text` with `NativeText`, and `kept::Popover`. `appkit` got what they stand on:
  `ns_window`, `native_view`, `open_clear_window`, `gpui_class`, `restrict`, `never_key_with_key_look`. Ten pictures of
  Untype-2's windows (assistant, model popover, transcription, dropdown, Push-to-Act; light and dark) are the same in
  every pixel before and after. Open: off macOS there is no selectable text and no popover (untype-w2 has its own
  stand-ins); a plain button takes no keyboard; the click that selects text was not tried by a test here; **not built
  on Windows since** (the machine was off); Trail and Fixer use none of them yet.

- **Symbols by name off macOS** (2026-12-27, for untype-w2): `controls` and `form` drew a dashed circle for every
  symbol given by its SF Symbols name where the system has none. They now ask `symbols::named`, which uses the table an
  application gives once with `symbols::stand_ins_by_name`; without a table nothing changes. Trail and Fixer give
  none yet. 20 tests (the 19 and `a_symbol_by_name_takes_the_applications_icon`) pass on the Mac and on Windows.

- **The library on Windows** (2026-12-27): `kept` builds and the 19 tests pass on Windows 11 for ARM; the state, what
  a menu lacks there and what was not tried (no click, no key, dark) are in
  `docs/plans/plan-002-kept-without-macos.md`, "State". Waiting for the user: whether a menu on Windows stays
  Windows' own or is drawn in the look of macOS. Not done: Inter and the colours off macOS, the probes of the fields,
  the title bar.

- **Fixer's screens were not looked at with `kit` in macOS 26's look** (2026-12-27; the user's decision that this look is
  the base). `kit` keeps its names and is drawn with `form`'s and `sheet`'s measurements, so every screen of Fixer that
  uses it changes: push button 22 to 24 high, small 18 to 20, text field 22 to 26, switch 26 x 15 to 44 x 20, check box
  14 to 16, segmented 22 to 24, an alert's button 28 to 30, and a sheet stands in the middle of the window instead of
  coming down from its top. A place that gave such a control a fixed room may clip or shift. Fixer's tests pass (82,
  1 ignored); they do not measure these. Also open there: Fixer is linked for the macOS 14 SDK (`fixer/app/build.rs`),
  so the system still draws its title bar, window buttons and menus the older way beside the new controls; Fixer's
  screens that draw controls of their own without `kit` (`window.rs`, `compose.rs`, `message_window.rs`) keep the older
  look; `kit` does not know the key window; `pulldown`'s `active` and `shade`'s `middle` no longer change anything.
  The drawing of before is kept as `docs/reference/kit-before-macos26.rs.txt` (the whole file as Fixer had it), and
  Fixer's own tag `before-gpui-lib` holds it as `app/src/kit.rs`.
- **The controls are one of each since 2026-12-27; the applications were not looked at with them.** `controls` holds
  them; `sheet`, `form` and `kit` hand them on. Where Trail's Settings pages had been read differently from its sheets,
  the sheets' values were kept: a push button's corners 6.5 (was 6) and its grey #ECECEC (was #E4E4E4), the check box
  14 points and grey (was 16 with a border), a text field's corners 6 (was 6.5) with its border a point outside the
  26 points it is given. Neither was compared with the system's own controls of macOS 26. A page's controls are drawn
  as in the key window (a page is given no window), and so are Fixer's.
- **The screens' own controls were moved to the library on 2026-12-27; none of it was looked at on screen.** Added to
  `controls` for it: `button_with`, `symbol_button`, `plain_pulldown`, `plain_pulldown_of`, `capsule`, `capsule_shell`,
  `chip_shell`, `search_field`, `search_frame`, `clear_button`, `area_frame`, `tick_of`, `radio`, `stepper`,
  `small_segment`, `small_segment_track`, `bar_toggle`, `fold_handle`, `page_tab`. Their sizes were chosen from what
  the two applications drew, not measured against the system's controls; they are tested for size
  (`tests/controls.rs`) and are not in the example windows yet. Still drawn by the applications: Trail's
  `written::link` (a link with a symbol, cut when long), `assistant::glyph` (a symbol button of any size), its
  toolbar's section buttons and a borderless pop-up with a round arrow (Terminal, model); Fixer's title and location
  inputs of the event editor and compose's upload chip. Seven menus of Trail still open the kit's `dropdown_menu`.
- **Added for a third application, untype (2026-12-27); three things were not measured or are not the system's.** `controls`
  got each control of a given width and state: `push_button` (faces plain, default, tinted, on; symbol, words or both),
  `menu_button`, `switch_of`, `check`, `segments`, `stepper_of`, `progress`, `turning`, `group_shell`, `group_rule`,
  `scroll_bar` (dragged, paged), `thin_bar`, `typing` (the kit's text engine for one line, a secret or several lines, its
  colours from an `Ink` and not from the theme), the sizes, `ink_of`, `Ink::clear`; `symbols::size_of`. Nothing that Trail
  and Fixer draw was changed. The sizes were read from AppKit's own controls of macOS 26 (a small program linked without
  the macOS 14 stamp): button 24 high with 12 at each side, small 20 with 10, segmented 24, check box 16, bar 8, spinner
  16, field 24; the clear fills black 7.8 % and white 7.9 % (disabled 4 %, a switch that is off 10 %), a disabled
  switch's colour 70 %. Open: `stepper_of` is 15 x 22 like `stepper`, the system's is 20 x 24; the pace of `turning` (10
  steps a second) was not measured; the dark `Ink.fill` (#444444) is lighter than the system's button on the same page.
  A switch does not slide and a list does not unfold: nothing here is animated.
- **`kept` and `appkit` came from untype on 2026-12-27** (about 2,100 lines, the user's decision; untype is their only user so far).
  Open: `kept::menu` (a line carries what it runs; placed by `NSPopUpButtonCell`) stands beside `menu` (a line carries an
  action of GPUI), and `kept::help` (the system's tool tip) beside `hint` (drawn): making them one would change what
  Trail and Fixer show, so it is the user's decision. A drawn field can be read through Accessibility but not written to:
  another program's dictation has to paste. Trail and Fixer keep their own fields; `kept::TextField` could replace them.
- **The controls window was looked at once, in the light appearance and as a window that is not the key one**
  (2026-12-27, a picture of `cargo run --example controls`): every control is drawn; the dark appearance and the key
  window's colours were not looked at. The gallery of the title bar's pieces was looked at the same way.
- **Trail and Fixer on the controls of the library are not installed** (2026-12-27): their tests give what they gave
  before (Trail 135 passed and 1 ignored, Fixer 82 passed and 1 ignored); no screen of either was looked at.
- **Differences between Trail and Fixer kept as they were**, each waiting for a decision before they are made the same:
  - A menu asked for by the right button: Fixer opens the system's context menu at the click (`popUpContextMenu`), Trail
    opens every menu at the point it is given. Here: off unless the application calls `menu::context_menus_at_click`.
  - The side bar's fill in light: `#e6e4e3` in Fixer, `#eeedec` in Trail. Both stay in the applications.
  - Fixer also sets the placeholder's colour and the insertion point's colour on the kit's theme; Trail does not.
    Stays in Fixer.
- **`icons::ExtraIcons` is one list for all applications** (the icons Trail and Fixer need beyond the kit's default set).
  An application that needs another icon adds it here; a way for an application to add its own is not built.
- **The symbols' pictures for a menu's lines** are written to `<temp>/<program>-symbols-<pid>/` and never removed by the
  library (as in both applications before).
- **Next by the plan**: the screens that draw controls of their own beside these (phase 4), after the decisions above.

## Dependency vetting log

- 2026-12-27: no crate that Trail and Fixer do not already build. `gpui-kit` =1.1.0 (exact pin, vetted in Trail on
  2026-12-24 and in Fixer on 2026-12-27), `raw-window-handle` 0.6.2 (already in their builds through GPUI), `objc2` 0.6.5,
  `objc2-foundation` 0.3.2, `objc2-app-kit` 0.3.2, `block2` 0.6.2 (the versions of their manifests). `Cargo.lock` was taken
  from Trail's application, so the resolved versions are the same. `cargo audit` on it: no vulnerability; 5 warnings of
  unmaintained crates that come with GPUI (`paste`, `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`).

## Completed

- 2026-12-27: under version control: the private repository `BikS2013-worktrail/gpui-lib`, branch `main`.
- 2026-12-27: the library made from the copies Trail and Fixer kept: `hint`, `icons`, `symbols`, `menu`, `chrome`, `looks`,
  and `testing`. 5 tests pass; the gallery starts.
- 2026-12-27: Trail's application built on it (in its working tree, not committed): 1,026 lines of its own go; its tests
  give what they gave before (135 passed, 1 ignored).
- 2026-12-27: Fixer's application built on it too (its commit `3b860ec`; 1,145 lines of its own go), installed and looked at
  by the user; Trail's committed (`309fae0`) and installed. Both have the tag `before-gpui-lib`.
- 2026-12-27: the controls moved here: `kit` (Fixer's `kit.rs`, 449 lines), `sheet` (Trail's `sheet.rs`) and `form`
  (Trail's `settings::ui`), with a window that shows them (`examples/controls.rs`) and 4 tests (`tests/controls.rs`); the
  applications' files hand them on. 9 tests pass here.
