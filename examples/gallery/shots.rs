//! The pictures of the gallery, drawn off screen: a light and a dark sheet of each group, and of the window itself.

use std::path::Path;
use std::sync::Arc;
use std::task::{Poll, Waker};
use std::time::Duration;

use gpui_kit::test::{TestEventExt, TestWindowExt};
use gpui_kit::*;
use image::RgbaImage;
use tilework_gpui::{Assets, Hooks, Mode, Theme, tokens};

use super::pages::{Act, PAGES, Page, spot_bounds};
use super::{Gallery, MODES};

const PAGE_W: f32 = 760.;
// Higher than any page, to find out how high each is.
const TALL: f32 = 4000.;
// Room for a dialog or a menu over a short page.
const OPEN_MIN: f32 = 460.;
const WINDOW: Size<Pixels> = size(px(1100.), px(800.));

/// 22 December 2026, so that the pictures are the same every day.
fn now_ms() -> i64 {
    1_797_940_800_000
}

pub fn write(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
        let mut groups: Vec<&str> = PAGES.iter().map(|p| p.group).collect();
        groups.dedup();
        for group in groups {
            let shots: Vec<_> = PAGES
                .iter()
                .enumerate()
                .filter(|(_, p)| p.group == group)
                .flat_map(|(i, page)| shots_of(i, page, mode))
                .collect();
            let file = format!("{}-{name}.png", group.to_lowercase().replace(' ', "-"));
            sheet(&shots).save(dir.join(file)).unwrap();
        }
        let window = shoot(0, WINDOW, false, None, mode).0;
        window.save(dir.join(format!("window-{name}.png"))).unwrap();
    }
}

// The page as it is, and once more for each thing that opens on it.
fn shots_of(i: usize, page: &Page, mode: Mode) -> Vec<RgbaImage> {
    let (_, end) = shoot(i, size(px(PAGE_W), px(TALL)), true, None, mode);
    let still = shoot(i, size(px(PAGE_W), end), true, None, mode).0;
    let open = size(px(PAGE_W), end.max(px(OPEN_MIN)));
    let opened = page.opens.iter().map(|act| shoot(i, open, true, Some(act), mode).0);
    std::iter::once(still).chain(opened).collect()
}

fn shoot(i: usize, size: Size<Pixels>, bare: bool, act: Option<&Act>, mode: Mode) -> (RgbaImage, Pixels) {
    let text = platform::current_platform(true).text_system();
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
            cx.new(|cx| Gallery {
                bare,
                mode: MODES.iter().position(|m| *m == mode).unwrap(),
                ..Gallery::new(i, window, cx)
            })
        })
    });
    cx.run_until_parked();
    let (window, gallery) = ready(opening);
    let frame = |cx: &mut HeadlessAppContext| {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .unwrap();
        // Past the wait of a loading list and of a tooltip.
        cx.advance_clock(Duration::from_millis(700));
        cx.run_until_parked();
    };
    frame(&mut cx);
    frame(&mut cx);
    if let Some(act) = act {
        cx.update_window(window, |_, window, cx| {
            let (name, button) = match *act {
                Act::Click(name) | Act::ClickEnd(name) => (name, Some(MouseButton::Left)),
                Act::RightClick(name) => (name, Some(MouseButton::Right)),
                Act::Hover(name) => (name, None),
            };
            let spot = spot_bounds(name);
            let mut at = spot.center();
            match act {
                // A field has its label above it.
                Act::Click(_) => at.y = spot.bottom() - tokens::H_CONTROL / 2.,
                Act::ClickEnd(_) => at.x = spot.right() - tokens::H_CONTROL,
                Act::RightClick(_) | Act::Hover(_) => {}
            }
            window.pointer_move(at, None, cx);
            if let Some(button) = button {
                window.pointer_down(at, button, cx);
                window.pointer_up(at, button, cx);
            }
        })
        .unwrap();
        cx.run_until_parked();
        frame(&mut cx);
    }
    cx.update_window(window, |_, window, cx| window.render_frame(cx))
        .unwrap();
    let end = cx.update(|cx| gallery.read(cx).end.get());
    (cx.capture_screenshot(window).unwrap(), end)
}

// Opening a window off screen waits for nothing.
fn ready<T: 'static>(task: Task<Result<T>>) -> T {
    let mut task = std::pin::pin!(task);
    match task.as_mut().poll(&mut std::task::Context::from_waker(Waker::noop())) {
        Poll::Ready(done) => done.unwrap(),
        Poll::Pending => panic!("the window did not open"),
    }
}

// Two columns, each picture under the shorter one.
fn sheet(shots: &[RgbaImage]) -> RgbaImage {
    let w = shots[0].width();
    let mut ends = [0, 0];
    let at: Vec<_> = shots
        .iter()
        .map(|shot| {
            let col = usize::from(ends[1] < ends[0]);
            let y = ends[col];
            ends[col] += shot.height();
            (col as u32 * w, y)
        })
        .collect();
    let columns = if ends[1] == 0 { 1 } else { 2 };
    let mut sheet = RgbaImage::from_pixel(w * columns, ends[0].max(ends[1]), *shots[0].get_pixel(0, 0));
    for (shot, (x, y)) in shots.iter().zip(at) {
        image::imageops::replace(&mut sheet, shot, x.into(), y.into());
    }
    sheet
}
