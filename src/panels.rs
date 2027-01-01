//! Native dialogs: `NSAlert` sheets for `.alert` and `.confirmationDialog`,
//! `NSOpenPanel` for folder and file choosing, and the Finder / pasteboard
//! helpers an application calls on `NSWorkspace` and `NSPasteboard`.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{App, SharedString, Window};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSAlert, NSAlertStyle, NSOpenPanel};
use objc2_foundation::{NSArray, NSString, NSURL};

use objc2::MainThreadMarker;

use crate::appkit::ns_window;

/// GPUI runs an application on the main thread, and every call here is made from its callbacks.
fn mtm() -> MainThreadMarker {
    MainThreadMarker::new().expect("a panel is shown from the main thread")
}

fn ns_string(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

/// `ButtonRole`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonRole {
    #[default]
    Normal,
    /// `.cancel`: answers Escape.
    Cancel,
    /// `.destructive`.
    Destructive,
}

/// `NSAlert.Style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertStyle {
    #[default]
    Informational,
    Warning,
    Critical,
}

/// An `NSAlert`, shown as a sheet on the window (what SwiftUI's `.alert` and
/// `.confirmationDialog` present on macOS) or app-modal.
///
/// ```ignore
/// // .alert("Couldn't change the document", …) { Button("OK", role: .cancel) {} } message: { Text(error) }
/// Alert::new("Couldn't change the document").message(error).button("OK", ButtonRole::Cancel)
///     .show(window, cx, |_, _, _| {});
///
/// // .confirmationDialog(title, titleVisibility: .visible) { Button("Move to Trash", role: .destructive) {…}; Button("Cancel", role: .cancel) {} } message: {…}
/// Alert::new(title).message(message)
///     .button("Move to Trash", ButtonRole::Destructive)
///     .button("Cancel", ButtonRole::Cancel)
///     .show(window, cx, move |index, window, cx| if index == 0 { … });
/// ```
pub struct Alert {
    title: SharedString,
    message: Option<SharedString>,
    style: AlertStyle,
    buttons: Vec<(SharedString, ButtonRole)>,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Alert { title: title.into(), message: None, style: AlertStyle::Informational, buttons: Vec::new() }
    }
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
    pub fn style(mut self, style: AlertStyle) -> Self {
        self.style = style;
        self
    }
    /// Adds a button. The first one added is the default (Return) button, as in `NSAlert`.
    pub fn button(mut self, title: impl Into<SharedString>, role: ButtonRole) -> Self {
        self.buttons.push((title.into(), role));
        self
    }

    fn build(&self) -> Retained<NSAlert> {
        let alert = NSAlert::new(mtm());
        alert.setAlertStyle(match self.style {
            AlertStyle::Informational => NSAlertStyle::Informational,
            AlertStyle::Warning => NSAlertStyle::Warning,
            AlertStyle::Critical => NSAlertStyle::Critical,
        });
        alert.setMessageText(&ns_string(&self.title));
        if let Some(message) = &self.message {
            alert.setInformativeText(&ns_string(message));
        }
        for (index, (title, role)) in self.buttons.iter().enumerate() {
            let button = alert.addButtonWithTitle(&ns_string(title));
            button.setTag(index as isize);
            match role {
                ButtonRole::Cancel => button.setKeyEquivalent(&ns_string("\u{1b}")),
                ButtonRole::Destructive => button.setHasDestructiveAction(true),
                ButtonRole::Normal => {}
            }
        }
        alert
    }

    /// Shows the alert as a sheet on `window`; `on_result` gets the index of
    /// the pressed button (in the order they were added).
    pub fn show(self, window: &mut Window, cx: &mut App, on_result: impl FnOnce(usize, &mut Window, &mut App) + 'static) {
        let Some(ns_window) = ns_window(window) else { return };
        let alert = self.build();
        let answer: Rc<Cell<Option<isize>>> = Rc::new(Cell::new(None));
        let answer_in_block = answer.clone();
        let block = block2::RcBlock::new(move |code: isize| answer_in_block.set(Some(code)));
        alert.beginSheetModalForWindow_completionHandler(&ns_window, Some(&block));
        let handle = window.window_handle();
        // The completion block runs inside AppKit; a task picks the answer up.
        cx.spawn(async move |cx| {
            let _keep = (alert, block);
            let code = loop {
                if let Some(code) = answer.get() {
                    break code;
                }
                cx.background_executor().timer(Duration::from_millis(30)).await;
            };
            // Buttons carry their index as tag; NSAlert reports tag-based codes
            // only for the 4th button on, the first three are 1000, 1001, 1002.
            let index = if code >= 1000 { (code - 1000) as usize } else { code.max(0) as usize };
            cx.update(|cx| {
                let _ = handle.update(cx, |_, window, cx| on_result(index, window, cx));
            });
        })
        .detach();
    }

    /// Runs the alert app-modally (`NSAlert.runModal()`, for a question
    /// that must be answered before the application goes on) and returns the button index.
    /// Call it from a task or an action handler, not from `render`.
    pub fn run_modal(self) -> usize {
        let code = self.build().runModal();
        if code >= 1000 { (code - 1000) as usize } else { code.max(0) as usize }
    }
}

/// `NSOpenPanel`, as a sheet on the window.
///
/// ```ignore
/// OpenPanel::folders().prompt("Use this folder")
///     .message("Choose the folder that holds your documents.")
///     .directory(current_folder)
///     .show(window, cx, |paths, window, cx| if let Some(folder) = paths.into_iter().next() { … });
/// ```
#[derive(Clone, Debug, Default)]
pub struct OpenPanel {
    pub can_choose_files: bool,
    pub can_choose_directories: bool,
    pub allows_multiple_selection: bool,
    pub can_create_directories: bool,
    pub prompt: Option<SharedString>,
    pub message: Option<SharedString>,
    pub directory: Option<PathBuf>,
}

impl OpenPanel {
    /// `canChooseDirectories = true`, `canChooseFiles = false`.
    pub fn folders() -> Self {
        OpenPanel { can_choose_directories: true, ..Default::default() }
    }
    pub fn files() -> Self {
        OpenPanel { can_choose_files: true, ..Default::default() }
    }
    pub fn multiple(mut self, allow: bool) -> Self {
        self.allows_multiple_selection = allow;
        self
    }
    pub fn can_create_directories(mut self, allow: bool) -> Self {
        self.can_create_directories = allow;
        self
    }
    pub fn prompt(mut self, prompt: impl Into<SharedString>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
    /// `directoryURL`.
    pub fn directory(mut self, directory: impl Into<PathBuf>) -> Self {
        self.directory = Some(directory.into());
        self
    }

    fn build(&self) -> Retained<NSOpenPanel> {
        let panel = NSOpenPanel::openPanel(mtm());
        panel.setCanChooseFiles(self.can_choose_files);
        panel.setCanChooseDirectories(self.can_choose_directories);
        panel.setAllowsMultipleSelection(self.allows_multiple_selection);
        panel.setCanCreateDirectories(self.can_create_directories);
        if let Some(prompt) = &self.prompt {
            panel.setPrompt(Some(&ns_string(prompt)));
        }
        if let Some(message) = &self.message {
            panel.setMessage(Some(&ns_string(message)));
        }
        if let Some(directory) = &self.directory {
            let url = NSURL::fileURLWithPath_isDirectory(&ns_string(&directory.to_string_lossy()), true);
            panel.setDirectoryURL(Some(&url));
        }
        panel
    }

    fn paths(panel: &NSOpenPanel) -> Vec<PathBuf> {
        let urls: Retained<NSArray<NSURL>> = panel.URLs();
        urls.iter().filter_map(|url| url.path().map(|p| PathBuf::from(p.to_string()))).collect()
    }

    /// Runs the panel app-modally, as `NSOpenPanel.runModal()`,
    /// and calls `on_result` with the chosen paths (empty when cancelled).
    pub fn show(self, window: &mut Window, cx: &mut App, on_result: impl FnOnce(Vec<PathBuf>, &mut Window, &mut App) + 'static) {
        let handle = window.window_handle();
        // The modal session is a nested run loop: run it from a task so GPUI
        // is not borrowed while the panel is up.
        cx.spawn(async move |cx| {
            let panel = self.build();
            let response = panel.runModal();
            let paths = if response == 1 { Self::paths(&panel) } else { Vec::new() };
            cx.update(|cx| {
                let _ = handle.update(cx, |_, window, cx| on_result(paths, window, cx));
            });
        })
        .detach();
    }
}

/// Does `work` on the main thread once the callback that asks for it has returned. What `NSWorkspace` does can turn
/// the run loop while it waits for the system; inside a click GPUI is borrowed, and a timer of its own that falls due
/// there borrows it again: a panic that ends the application. Can be asked for from any thread.
pub fn after_callback(work: impl Fn() + Send + 'static) {
    let block = block2::RcBlock::new(work);
    unsafe {
        let queue: Retained<AnyObject> = msg_send![objc2::class!(NSOperationQueue), mainQueue];
        let _: () = msg_send![&*queue, addOperationWithBlock: &*block];
    }
}

/// `NSWorkspace.shared.activateFileViewerSelecting([url])`: Show in Finder, after the callback that asks for it.
pub fn show_in_finder(path: &Path) {
    let path = path.to_path_buf();
    after_callback(move || unsafe {
        let workspace: Retained<AnyObject> = msg_send![objc2::class!(NSWorkspace), sharedWorkspace];
        let url = NSURL::fileURLWithPath(&ns_string(&path.to_string_lossy()));
        let urls = NSArray::from_retained_slice(&[url]);
        let _: () = msg_send![&*workspace, activateFileViewerSelectingURLs: &*urls];
    });
}

/// `NSWorkspace.shared.open(url)` for a file or folder, after the callback that asks for it.
pub fn open_path(path: &Path) {
    let path = path.to_path_buf();
    after_callback(move || unsafe {
        let workspace: Retained<AnyObject> = msg_send![objc2::class!(NSWorkspace), sharedWorkspace];
        let url = NSURL::fileURLWithPath(&ns_string(&path.to_string_lossy()));
        let _: bool = msg_send![&*workspace, openURL: &*url];
    });
}

/// `NSPasteboard.general.clearContents(); setString(text, forType: .string)`.
pub fn copy_to_pasteboard(text: &str) {
    unsafe {
        let pasteboard: Retained<AnyObject> = msg_send![objc2::class!(NSPasteboard), generalPasteboard];
        let _: isize = msg_send![&*pasteboard, clearContents];
        let kind = NSString::from_str("public.utf8-plain-text");
        let _: bool = msg_send![&*pasteboard, setString: &*ns_string(text), forType: &*kind];
    }
}
