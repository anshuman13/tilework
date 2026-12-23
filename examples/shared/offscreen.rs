//! A window of an example drawn off screen: it is never shown and takes no focus.

use std::sync::Arc;
use std::task::{Poll, Waker};
use std::time::Duration;

use gpui_kit::test::TestWindowExt;
use gpui_kit::*;
use image::RgbaImage;
use tilework_gpui::{Assets, Hooks, Mode, Theme};

/// 22 December 2026, so that the pictures are the same every day.
fn now_ms() -> i64 {
    1_797_940_800_000
}

pub struct Shot<V> {
    pub cx: HeadlessAppContext,
    #[allow(dead_code, reason = "only one of the examples reads it")]
    pub view: Entity<V>,
    window: AnyWindowHandle,
}

impl<V: Render> Shot<V> {
    pub fn open(
        size: Size<Pixels>,
        mode: Mode,
        view: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        // The text system of the Mac is only for the main thread, where no test runs. In a test the text is not drawn.
        #[cfg(not(test))]
        let text = platform::current_platform(true).text_system();
        #[cfg(test)]
        let text = Arc::new(NoopTextSystem::new());
        Self::open_with(text, size, mode, view)
    }

    /// The same with other letters.
    pub fn open_with(
        text: Arc<dyn PlatformTextSystem>,
        size: Size<Pixels>,
        mode: Mode,
        view: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        let mut cx = HeadlessAppContext::with_platform(text, Arc::new(Assets), platform::current_headless_renderer);
        let opening = cx.update(|cx| {
            gpui_kit::init(cx);
            let hooks = Hooks {
                now_ms,
                ..Hooks::default()
            };
            tilework_gpui::init_with(hooks, cx);
            // What fades in would be caught half way.
            cx.set_reduce_motion(true);
            Theme::follow(mode, WindowAppearance::Light, cx);
            let bounds = Bounds {
                origin: Point::default(),
                size,
            };
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: false,
                show: false,
                ..Default::default()
            };
            open_window(options, cx, move |window, cx| {
                Theme::sync_components(window, cx);
                cx.new(|cx| view(window, cx))
            })
        });
        cx.run_until_parked();
        let (window, view) = ready(opening);
        let mut shot = Self { cx, window, view };
        shot.frame();
        shot.frame();
        shot
    }

    /// Does something in the window, such as a click, and draws what comes of it.
    pub fn act(&mut self, act: impl FnOnce(&mut Window, &mut App)) {
        self.cx
            .update_window(self.window, |_, window, cx| act(window, cx))
            .unwrap();
        self.cx.run_until_parked();
        self.frame();
    }

    pub fn picture(&mut self) -> RgbaImage {
        self.draw();
        self.cx.capture_screenshot(self.window).unwrap()
    }

    fn draw(&mut self) {
        self.cx
            .update_window(self.window, |_, window, cx| window.render_frame(cx))
            .unwrap();
    }

    fn frame(&mut self) {
        self.draw();
        // Past the wait of a loading list and of a tooltip.
        self.cx.advance_clock(Duration::from_millis(700));
        self.cx.run_until_parked();
    }
}

// Opening a window off screen waits for nothing.
fn ready<T: 'static>(task: Task<Result<T>>) -> T {
    let mut task = std::pin::pin!(task);
    match task.as_mut().poll(&mut std::task::Context::from_waker(Waker::noop())) {
        Poll::Ready(done) => done.unwrap(),
        Poll::Pending => panic!("the window did not open"),
    }
}
