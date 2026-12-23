//! The pictures of the gallery, drawn off screen: a light and a dark sheet of each group, and of the window itself.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use gpui_kit::base::ElementExt;
use gpui_kit::prelude::*;
use gpui_kit::test::TestEventExt;
use gpui_kit::*;
use image::RgbaImage;
use tilework_gpui::{Mode, Theme, kit, tokens};

use super::components::{self, Draw, Sample};
use super::offscreen::Shot;
use super::pages::{Act, PAGES, Page, spot_bounds};
use super::{Gallery, MODES};

const PAGE_W: f32 = 760.;
// Higher than any page, to find out how high each is.
const TALL: f32 = 4000.;
// Room for a dialog or a menu over a short page.
const OPEN_MIN: f32 = 460.;
// The page in the picture of the window, which the README shows.
const WINDOW_PAGE: &str = "Text";
const WINDOW: Size<Pixels> = size(px(1100.), px(800.));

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
        let page = PAGES.iter().position(|p| p.name == WINDOW_PAGE).unwrap();
        let window = shoot(page, WINDOW, false, None, mode).0;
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
    let mut shot = Shot::open(size, mode, move |window, cx| Gallery {
        bare,
        mode: MODES.iter().position(|m| *m == mode).unwrap(),
        ..Gallery::new(components::Page::all().len() + i, window, cx)
    });
    if let Some(act) = act {
        shot.act(|window, cx| {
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
        });
    }
    let picture = shot.picture();
    (picture, shot.end())
}

impl Shot<Gallery> {
    fn end(&mut self) -> Pixels {
        let view = self.view.clone();
        self.cx.update(|cx| view.read(cx).end.get())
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

const SAMPLE_W: f32 = 640.;

/// One sample alone in a window.
struct Stage {
    draw: Draw,
    view: Option<AnyView>,
    end: Rc<Cell<Pixels>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawn = match self.draw {
            Draw::Still(draw) => draw(window, cx),
            Draw::View(view) => {
                let view = self.view.get_or_insert_with(|| view(window, cx));
                view.clone().into_any_element()
            }
        };
        let end = self.end.clone();
        let page = div()
            .w_full()
            .p(tokens::SPACE_24)
            .child(drawn)
            .on_prepaint(move |b, _, _| end.set(b.bottom()));
        kit::root(&Theme::of(cx).c).items_start().child(page)
    }
}

/// The pictures of the pages in `docs/components`, or of the ones named.
pub fn write_docs(only: &[String]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/components/images");
    std::fs::create_dir_all(&dir).unwrap();
    let pages = components::Page::all();
    let asked = pages
        .iter()
        .filter(|p| only.is_empty() || only.iter().any(|o| o == p.slug));
    for page in asked {
        for sample in page.samples {
            for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                let file = format!("{}-{}-{name}.png", page.slug, sample.name);
                picture(sample, mode).save(dir.join(file)).unwrap();
            }
        }
    }
}

fn picture(sample: &Sample, mode: Mode) -> RgbaImage {
    let stage = |h: Pixels| {
        let draw = sample.draw;
        let end = Rc::new(Cell::default());
        let seen = end.clone();
        let shot = Shot::open(size(px(SAMPLE_W), h), mode, move |_, _| Stage { draw, view: None, end });
        (shot, seen.get())
    };
    let (_, end) = stage(px(TALL));
    let (mut shot, _) = stage(end.max(px(sample.room)));
    let corner = tokens::SPACE_24;
    for act in sample.acts {
        let (x, y, button) = match *act {
            components::Act::Click(x, y) => (x, y, Some(MouseButton::Left)),
            components::Act::RightClick(x, y) => (x, y, Some(MouseButton::Right)),
            components::Act::Hover(x, y) => (x, y, None),
        };
        let at = point(corner + px(x), corner + px(y));
        shot.act(move |window, cx| {
            window.pointer_move(at, None, cx);
            if let Some(button) = button {
                window.pointer_down(at, button, cx);
                window.pointer_up(at, button, cx);
            }
        });
    }
    shot.picture()
}
