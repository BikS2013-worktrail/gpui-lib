# gpui-lib

The library of controls and pieces shared by the GPUI applications of `~/worktrail` (Trail, Fixer): what makes them look
like macOS applications, drawn with GPUI (gpui-kit). Started on 2026-12-27 at the user's request, by the plan
`docs/plans/plan-001-shared-drawn-controls.md`; the user's decisions: controls are **drawn with GPUI** (not AppKit controls
embedded or drawn into pictures), the folder is `~/worktrail/gpui-lib`, the repository `BikS2013-worktrail/gpui-lib`
(public since 2026-12-29), and the trial is with Fixer and Trail before any other application.

**Start here:** `README.md` (what each module gives and how an application uses it), the plan, `Issues - Pending Items.md`.

## Rules

- Nothing here knows an application: no type, text, symbol table or measured colour of Trail or Fixer. What differs between
  applications is given by the caller, or asked for by a call the application makes once (`menu::context_menus_at_click`).
- Moving a piece here must change nothing an application draws or does. Where two applications differ, the difference
  is kept (a parameter, an opt-in call) and written in `Issues - Pending Items.md`; making them the same is the user's
  decision, never a side effect.
- The pins are the applications' pins (`gpui-kit = "=1.1.0"`, `objc2` 0.6.5 and its framework crates 0.3.2, `block2` 0.6.2,
  `raw-window-handle` 0.6.2). A new dependency needs the vetting procedure first; an upgrade of the kit is made here and in
  every application together.
- Every piece has its test in `tests/` and its place in a window of `examples/` (`gallery.rs`: the title bar, symbols,
  menus, hint; `controls.rs`: the three families of controls).
- The look of macOS 26 is the base of every control (the user's decision of 2026-12-27), and there is one control of
  each kind, in `controls`. `sheet`, `form` and `kit` only hand it on under the names the applications call: a number
  or a colour of a control is never written in them, nor in an application. A control an application needs and the
  library lacks is added to `controls`, with its test and its place in the example window.
- No version-control operation unless the user asks.

## Build and test

See `README.md`. Run cargo from this folder (the target folder is named by `.cargo/config.toml`).
