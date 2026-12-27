# gpui-lib

Controls and pieces of a macOS-looking application drawn with GPUI (gpui-kit), shared by the applications of
`~/worktrail`. Started on 2026-12-27 from what Trail and Fixer each kept a copy of.

| Module | What it gives |
|---|---|
| `looks` | The system font at macOS's sizes (`init`), the system's colours for the appearance in use (`system::label`, `secondary`, `tertiary`, `quaternary`, `separator`, `window`, `glass`, `glass_edge`) |
| `symbols` | SF Symbols drawn by AppKit while the program runs, Lucide's icons elsewhere (`Symbol`, `sf`, `framed`, `symbol`); the accent colour; Finder's icon of a kind of file; whether scroll bars are always shown |
| `icons` | A program's icon assets (`AppAssets`), a small icon, the icon of a file by its kind |
| `menu`, `chrome` | The system's own `NSMenu` from `Entry` lines (`show_menu`, `show_small_menu`, `show_picker`, `show_menu_on`), kept for a test to read (`menu::Asked`); hairline borders; the title bar's glass and its buttons; a page's button |
| `hint` | The word about a control, beside the pointer after 450 ms |
| `testing` (feature `test-support`) | What a window's last frame drew, the lines of the menu last asked for and the action of one of them |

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

- `cargo build && cargo test`: 5 tests on 2026-12-27 (`tests/pieces.rs`: the pieces drawn in a window without a screen).
- `cargo run --example gallery`: a window with every piece, for looking at them.
