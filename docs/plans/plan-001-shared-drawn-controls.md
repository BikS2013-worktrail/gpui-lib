# Plan 001: a shared library of drawn controls

Asked for by the user on 2026-12-27, after the four GPUI projects (Fixer, Trail, Untype-2, untype-studio-2) were read and
each was found to keep its own "macOS look" layer. The user's decisions: the controls are drawn with GPUI; the folder is
`~/worktrail/gpui-lib`, the repository a private one in `BikS2013-worktrail`; first Fixer and Trail, everything committed and
pushed before they change; the other applications are decided after the trial is checked.

## Decisions

- One crate in its own repository; the applications depend on it by path (`../../gpui-lib`).
- `gpui-kit = "=1.1.0"`, the compiler of the applications (1.100.1).
- No type of an application in the library; what differs between applications is given by the caller.
- Every control has its test and its place in the gallery, in every state: at rest, pressed, off, with the keys, light and dark.

## Phases

| | Phase | Done when | State on 2026-12-27 |
|---|---|---|---|
| 1 | The skeleton: crate, gallery, test helpers | the library builds and its tests pass | Done |
| 2 | Foundations with no visible change: `hint`, `icons`, `symbols`, `menu`, `chrome`, `looks`; the copies leave Fixer and Trail | their tests pass and their screens are the same | Done: both applications are built on it, committed, installed and looked at by the user |
| 3 | The controls, one of each: buttons, switch, checkbox, pop-up, segmented, fields, search field; grouped forms; sheets and alerts; list pieces. Merged from Fixer's `kit.rs` and Trail's `sheet.rs` and `settings::ui` (Trail has 8 push buttons, 5 checkboxes, 6 palettes) | each has its test and its gallery page, in light and dark | In part: the three families are in the library as they were measured (`kit`, `sheet`, `form`), with tests and a window that shows them, and the applications use them from here. Not done: one of each (every merge is a visible change, listed in `Issues - Pending Items.md` for the user's decision); the search field and the list pieces of the screens; the dark appearance was not looked at |
| 4 | The screens take them: Trail first, then Fixer's screens that go round `kit.rs` (`window.rs`, `compose.rs`, `message_window.rs`) | screen by screen, compared by pictures | Open |
| 5 | Composite pieces, after they are freed of their application: the date field, selectable text, the table, Markdown | as phase 3 | Open |
| 6 | The other applications | the user's decision after the trial | Open |

## Risks

- Measurements differ between the applications: merging changes a few pixels somewhere. Each such change is a decision,
  never a silent choice (`Issues - Pending Items.md` lists the ones met).
- With an exact pin, every application upgrades GPUI together with the library.
- A drawn control is an imitation: every state is written by hand and does not follow a change of macOS by itself.
