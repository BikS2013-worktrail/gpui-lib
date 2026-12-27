# Issues - Pending Items

## Pending

- **Fixer does not use the library yet** (2026-12-27): its tree had uncommitted work of another session
  (`app/src/reader.rs`, `crates/fixer-core/src/drafts.rs`), so it was left alone. Its copies to replace: `hint.rs`,
  `icons.rs`, `symbols.rs`, `menu.rs`, `chrome.rs`, and the shared part of `looks.rs`. It must call
  `menu::context_menus_at_click` at start (below).
- **The gallery was not looked at by eye** (2026-12-27): it was started, opened its window (760 × 441) and wrote no
  error; nobody compared what it draws. Trail built on the library was looked at by the user and found right (2026-12-27).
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
- **Next by the plan**: the controls (buttons, switch, checkbox, pop-up, segmented, fields, grouped forms, sheets and
  alerts, list pieces), merged from Fixer's `kit.rs` and Trail's `sheet.rs` and `settings::ui`.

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
