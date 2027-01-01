//! The two pieces that are AppKit's own (`kept::native_selectable_text`, `kept::Popover`) in a real window. They need the
//! main thread and the screen, so this runs only when it is asked for, and shows a window for about two seconds:
//! `GPUI_LIB_ON_SCREEN=1 cargo test --test on_screen`

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use gpui_kit::base::Root;
    use gpui_kit::*;
    use gpui_lib::appkit::{ns_view, ns_window};
    use gpui_lib::kept::{NativeText, Popover, native_selectable_text};
    use gpui_lib::panels::after_callback;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_app_kit::NSFont;

    struct Page(NativeText);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().bg(white()).p(px(20.)).child(self.0.element())
        }
    }

    struct Empty;

    impl Render for Empty {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    pub fn run() {
        // A test that hangs must not keep its window on the screen.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(20));
            eprintln!("no answer in 20 seconds");
            std::process::exit(1);
        });
        gpui_kit::application().run(|cx| {
            gpui_kit::init(cx);
            cx.set_activation_policy(ActivationPolicy::Accessory);
            cx.spawn(async move |cx| {
                check(cx).await;
                println!("on_screen: ok");
                std::process::exit(0);
            })
            .detach();
        });
    }

    async fn wait(cx: &AsyncApp) {
        cx.background_executor().timer(Duration::from_millis(400)).await;
    }

    /// Turns the run loop as a call of the system can, longer than the timer of the test takes.
    fn turn_the_run_loop() {
        unsafe {
            let until: Retained<AnyObject> = msg_send![class!(NSDate), dateWithTimeIntervalSinceNow: 0.3f64];
            let run_loop: Retained<AnyObject> = msg_send![class!(NSRunLoop), currentRunLoop];
            let _: () = msg_send![&*run_loop, runUntilDate: &*until];
        }
    }

    /// What `show_in_finder` and `open_path` stand on. `GPUI_LIB_INSIDE=1` does the work inside the callback instead, as
    /// they did before 2027-01-02: the program then ends with "already borrowed".
    async fn check_after_callback(cx: &mut AsyncApp) {
        static DONE: AtomicBool = AtomicBool::new(false);
        let work = || {
            turn_the_run_loop();
            DONE.store(true, Ordering::SeqCst);
        };
        let ticks = Rc::new(Cell::new(0));
        let counted = ticks.clone();
        cx.update(|cx| {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_millis(50)).await;
                cx.update(|_| counted.set(counted.get() + 1));
            })
            .detach();
        });
        // As a click comes: from the run loop itself. A task like this one stands in the main queue, which is not turned
        // again inside itself, so the fault would not show.
        let app = cx.clone();
        let click = block2::RcBlock::new(move || {
            app.update(|_| {
                if std::env::var_os("GPUI_LIB_INSIDE").is_some() {
                    work();
                } else {
                    after_callback(work);
                    assert!(!DONE.load(Ordering::SeqCst), "not inside the callback");
                }
            })
        });
        unsafe {
            let run_loop: Retained<AnyObject> = msg_send![class!(NSRunLoop), mainRunLoop];
            let _: () = msg_send![&*run_loop, performBlock: &*click];
        }
        wait(cx).await;
        wait(cx).await;
        assert!(DONE.load(Ordering::SeqCst) && ticks.get() == 1);
    }

    async fn check(cx: &mut AsyncApp) {
        check_after_callback(cx).await;
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(60.), px(60.)), size(px(300.), px(200.))))), focus: false, ..Default::default() };
        let (page, made) = (Rc::new(RefCell::new(None)), Rc::new(Cell::new((0., 0.))));
        let (built, heights) = (page.clone(), made.clone());
        let window = cx
            .update(|cx| {
                cx.open_window(options, move |window, cx| {
                    let font = NSFont::systemFontOfSize(13.);
                    let words = "Text that is long enough for more than one line at this width.";
                    let mut text = |width| native_selectable_text(words, &font, black().into(), width, window, cx).expect("a label");
                    let (narrow, wide) = (text(120.), text(1000.));
                    let height = |text: &NativeText| unsafe { text.control.superview() }.expect("its host").frame().size.height;
                    heights.set((height(&narrow), height(&wide)));
                    let view = cx.new(|_| Page(narrow));
                    *built.borrow_mut() = Some(view.clone());
                    cx.new(|cx| Root::new(view, window, cx))
                })
            })
            .await
            .expect("the window");
        wait(cx).await;
        let (narrow, wide) = made.get();
        assert!(narrow > 2. * wide && wide > 10., "it wraps: {narrow} and {wide} high");
        let page = page.borrow().clone().unwrap();
        cx.update(|cx| {
            page.read_with(cx, |page, _| {
                let text = &page.0;
                assert!(text.control.window().is_some() && text.control.isSelectable() && !text.is_first_responder());
                text.set_text("Other words");
                assert_eq!(text.control.stringValue().to_string(), "Other words");
                // All of it can be selected. (The keyboard is GPUI's to give, with the click: not tried here.)
                unsafe { text.control.selectText(None) };
                assert_eq!(text.control.currentEditor().expect("its editor").selectedRange().length, "Other words".len());
            })
        });

        let closed = Rc::new(Cell::new(0));
        let told = closed.clone();
        let popover = cx.update(|cx| Popover::new(size(px(160.), px(80.)), 0.55, cx, move || told.set(told.get() + 1), |_, cx| cx.new(|_| Empty))).await.expect("the popover");
        let content = cx.update(|cx| popover.window.update(cx, |_, window, _| ns_window(window))).unwrap().unwrap();
        assert!(!popover.is_shown() && !content.isVisible());
        popover.keep_keyboard_in_popover(false);
        assert!(!content.canBecomeKeyWindow() && !content.canBecomeMainWindow());
        let below = Bounds::new(point(px(100.), px(20.)), size(px(60.), px(20.)));
        cx.update(|cx| window.update(cx, |_, window, _| popover.show_below(&ns_view(window).unwrap(), below))).unwrap();
        wait(cx).await;
        assert!(popover.is_shown() && content.isVisible());
        popover.set_content_size(size(px(200.), px(120.)));
        wait(cx).await;
        assert_eq!((content.frame().size.width, content.frame().size.height), (200., 120.));
        popover.close();
        // The closing is animated.
        for _ in 0..8 {
            if closed.get() > 0 {
                break;
            }
            wait(cx).await;
        }
        assert!(!popover.is_shown() && !content.isVisible(), "shown {} visible {}", popover.is_shown(), content.isVisible());
        assert_eq!(closed.get(), 1);
        // The rule holds for the marked window only.
        let key = cx.update(|cx| window.update(cx, |_, window, _| ns_window(window).unwrap().canBecomeKeyWindow())).unwrap();
        assert!(key);
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    if std::env::var_os("GPUI_LIB_ON_SCREEN").is_some() {
        return mac::run();
    }
    println!("on_screen: skipped (GPUI_LIB_ON_SCREEN=1 runs it on the screen)");
}
