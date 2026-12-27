# Plan 002: `kept` and `appkit` without macOS

Asked for by the user on 2026-12-27: a version of `kept` and `appkit` that does not depend on macOS, so that an
application built on the library can be given the same look on another system. Nothing of this plan is done; it was
written from a reading of the code as it stood at 18:00 that day, while `kept` was still being written in another
session.

## What was found

- **Most of `kept` is already GPUI only.** Of its 2,056 lines, `buttons`, `focus`, `scroll`, `mod` and nearly all of
  `values` and `fields` call nothing of macOS. The calls of macOS are in `menu` (247 lines), `tip` (79),
  `accessibility` (99) and three places of `fields`.
- **The library is declared for macOS only where it must be.** `objc2`, `objc2-app-kit`, `objc2-foundation` and
  `block2` are dependencies for `cfg(target_os = "macos")` only; `kept` and `appkit` are behind the same condition in
  `src/lib.rs`. So today `kept` does not exist on another system.
- **The kit already has a drawn menu.** `gpui_kit::component::menu::PopupMenu` (gpui-component 1.1.0) has lines with a
  check, an icon, a disabled state, a click handler or an action, separators, labels, submenus, a height limit with
  scrolling, and tests of its keys. The drawn menu of this plan stands on it; it is not written from nothing.
- **The kit is built for other systems.** Its manifest has dependencies for Windows and for the web, and a platform
  crate for everything but iOS and Android. This was read in the manifest, not tried.
- **Nothing was ever built for another system.** A try on 2026-12-27 (`cargo check --lib --target
  x86_64-unknown-linux-gnu`) stopped at once: the pinned compiler (1.100.1) has no Linux target installed.
- **`crate::menu` has the same gap.** Off macOS `menu::show` records what was asked and opens nothing, so Trail's and
  Fixer's menus would not open either. One drawn menu serves both ways to a menu.

## Decisions proposed (each is the user's to confirm)

- **One `kept`, not two.** Each call of macOS gets a second body for the other systems, chosen by the compiler
  (`#[cfg(target_os = "macos")]` and `#[cfg(not(...))]`), as `menu` and `symbols` already do. An application calls the
  same names everywhere.
- **Nothing changes on macOS.** The system's menu, tool tip and Accessibility stay there. A drawn menu falls behind a
  native view (Trail's defect of 2026-12-27, BUG-085), so it is never used where the system's menu exists.
- **`appkit` stays for macOS only.** Its three calls (the `NSView` GPUI draws into, a rectangle in that view's
  coordinates, a call that runs while a menu is open) have no meaning elsewhere. After this plan nothing off macOS needs
  them.
- **The work waits for the other session.** `kept` is being written elsewhere; this plan starts after that work is
  committed, or is done in that session.

## The user's answers (2026-12-27)

1. **Windows first**: the user has Windows in Parallels and can try it there. The Mac is an Apple M5, so that Windows
   is Windows for ARM; whether the build is for ARM, Intel or both is asked in the application's plan.
2. **The application is untype**: a new project `untype-w2` made of Untype-2 and untype-w
   (`~/aiwork/tools/untype-w2/docs/plans/plan-001-untype-on-windows-and-mac.md`).
3. **The typeface off macOS is Inter**, carried by the application; text widths will differ from macOS.
4. **The symbols off macOS stay Lucide's**, as `symbols` does today.

Where this plan says "the other system" below, read Windows; the check of phase 1 is made in the Windows machine
(the Microsoft build tools are there), not from the Mac.

## Phases

| | Phase | What changes | Done when |
|---|---|---|---|
| 1 | The library is checked for the other system | Install the target for the pinned compiler (`rustup target add … --toolchain 1.100.1`); `kept` leaves the macOS-only condition in `src/lib.rs`; every `use` of `objc2` and `crate::appkit` in `kept` goes behind the condition | `cargo check --lib --target <target>` passes with the parts of phases 2 to 5 still empty off macOS; `cargo test` on macOS passes as before |
| 2 | The drawn menu | A new module (proposed `drawn_menu`) builds the kit's `PopupMenu` in the look of the macOS 26 menu (numbers and colours in `controls`). `kept::menu::show_menu` off macOS turns `Menu`, `MenuItem` and `MenuAnchor` into it: `Context` at the point, `PullDown` under the button, `PopUp` with the line in use over the face. `crate::menu::show` off macOS turns its `Entry` lines into the same menu | a test opens each of the three anchors and a submenu, chooses a line by click and by keys, and sees the callback run after the menu closed; `menu::Asked` reads the same on both systems; the example window shows it |
| 3 | The tool tip | `kept::tip::help` off macOS shows the library's drawn hint (`crate::hint`) with the same text; `help_was_added` counts there too | the test of `tip` passes on both systems |
| 4 | The fields | Secure keyboard entry (`EnableSecureEventInput`) is macOS only: off macOS the password field has none, said in its documentation. `probe_insert_text` and `probe_mark_text` off macOS give the text to the field's `InputState` directly. `accessibility::make_findable` off macOS does nothing: it repairs a gap of GPUI on macOS only | the tests of the fields pass on both systems |
| 5 | What the system gave | Off macOS: the colours of `looks` and the accent from constants written in `controls` (light and dark, the values macOS 26 gives); `uses_legacy_scrollers` false; the typeface the user chose in question 3, named by the application | the example window is drawn with no call of the system for a colour |
| 6 | Looked at on the other system | The example windows (`controls`, `gallery`) are built and run on the real machine; every control is compared with its picture on macOS | the user has looked and the differences are written in `Issues - Pending Items.md` |
| 7 | The title bar | Off macOS there is no glass and no traffic lights of the system: the window's buttons and its bar are drawn | decided after phase 6; not part of `kept` |

Phases 2 to 5 do not depend on each other and can be done in any order after phase 1.

## Risks

- **A build that passes is not a program that works.** Phases 1 to 5 can be proved on this Mac only as far as the
  compiler and the tests' window go; how the menu is placed at the screen's edge, how the keys arrive and how text is
  drawn are seen only in phase 6.
- **The drawn menu is an imitation.** Type-to-select, the system's scrolling arrows and VoiceOver are the system's on
  macOS; off macOS there is what the kit's `PopupMenu` gives. What it lacks is listed after phase 2, not promised here.
- **Checking for another system from the Mac may need that system's libraries** (the kit's Linux platform is linked
  against the system's window libraries). If `cargo check` cannot pass on the Mac, phase 1 is done on the other machine.
- **Two bodies for one call can drift apart.** Each pair has one test that runs on both systems and reads the same
  result.
- **Text widths.** With another typeface every measured width (`button_title_width`, `pop_up_width`) gives other
  numbers; a window laid out by measured places must be looked at again.

## Not in this plan

- Trail and Fixer on another system: they call macOS themselves (the rendered document's view, the mail engine's
  windows).
- A change to anything drawn on macOS.

## State on 2026-12-27 (evening)

Done on Windows 11 for ARM (the user's Parallels machine; Rust 1.100.1, Visual Studio Build Tools 17.14):

- **Phase 1**: `kept` is no longer for macOS only; `appkit` and `kept::accessibility` are. `cargo build --examples`
  and `cargo test` pass there: 19 tests, the same as on the Mac. The examples were also built for Intel
  (`x86_64-pc-windows-msvc`) before this change; the Intel programs were not run.
- **Phase 2, in another way than planned**: GPUI 0.3.0 has no anchored popup window on Windows
  (`WindowKind::AnchoredPopup` answers "not supported" there), so a menu drawn by the library could only be drawn
  inside the window and be cut off by it. The kit has the system's own menu for Windows (`native_menu`, a Win32 pop-up
  menu), and both ways to a menu use it off macOS: `crate::menu::show` gives its lines' actions to it, and
  `kept::menu::show_menu` gives each line a number that is heard once for the application (`kept::init`). So on
  Windows a menu looks like a menu of Windows, not of macOS. Missing there: the symbol, the second line, the hint and
  the small size of a line; the line in use over a pop-up's face (the menu opens under the face, that line checked);
  a line that is both checked and disabled is shown disabled only. `crate::menu` off macOS sends the action to the
  window without the "home" the Mac's body uses when nothing has the keys.
- **Phase 3**: `kept::tip::help` off macOS is the library's drawn hint.
- **Phase 4, in part**: a password's field has no secure keyboard entry off macOS; `make_findable` does nothing there.
  `probe_insert_text` and `probe_mark_text` exist on macOS only.

Looked at in one picture of the screen (`controls.exe`, light): every control of the window is drawn, the window has
Windows' own title bar, the words are in Windows' typeface, and symbols that are SF Symbols on the Mac are Lucide's or
a dashed circle. **Not tried: any click or key** (no menu was opened, no field typed in), dark, the hint.

Open: the menu in the look of macOS (the user's decision: in the window and cut off by it, a window of the library's
own placed by hand, or Windows' menu as now); phase 5 (Inter, the colours); the probes off macOS; the title bar.
