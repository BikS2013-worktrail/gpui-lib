//! What a test of an application reads: everything a window's last frame drew that can be found, and the system's
//! menu last asked for (a test's window shows none).

use gpui_kit::{Action, App, Window};

/// Everything the last frame drew that a test can find: its id, what it says, where it is. For finding out what a
/// window shows when a test fails (`eprintln!("{}", seen(window))`).
pub fn seen(window: &Window) -> String {
    let mut all = gpui_kit::base::test_support::snapshots(window);
    all.retain(|one| one.visible());
    all.sort_by(|a, b| (a.bounds().origin.y, a.bounds().origin.x).partial_cmp(&(b.bounds().origin.y, b.bounds().origin.x)).unwrap_or(std::cmp::Ordering::Equal));
    all.iter().map(|one| format!("{:?} {:?} value {:?} @ {:.0},{:.0} {:.0}x{:.0}", one.path().last(), one.label(), one.value(), f32::from(one.bounds().origin.x), f32::from(one.bounds().origin.y), f32::from(one.bounds().size.width), f32::from(one.bounds().size.height))).collect::<Vec<_>>().join("\n")
}

/// The lines of the system's menu last asked for, as `chrome::said` writes them; none when no menu was asked for.
pub fn menu_lines(cx: &App) -> Vec<String> {
    cx.try_global::<crate::menu::Asked>().map(|asked| asked.lines.clone()).unwrap_or_default()
}

/// The action of a line of that menu, by its words: what the system's menu would dispatch when the line is chosen
/// (`menu::dispatch` gives it to the window). Panics when no menu was asked for, the line is not there or it cannot
/// be chosen: a test meant to choose it.
pub fn menu_action(cx: &App, words: &str) -> Box<dyn Action> {
    let asked = cx.try_global::<crate::menu::Asked>().expect("a menu was asked for");
    let at = asked.lines.iter().position(|line| line == words).unwrap_or_else(|| panic!("{words:?} is not a line of {:?}", asked.lines));
    asked.actions[at].as_ref().unwrap_or_else(|| panic!("{words:?} cannot be chosen")).boxed_clone()
}
