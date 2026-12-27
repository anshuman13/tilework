//! The pictures of `docs`, drawn off screen: one of each sample, and the one of the window that the README shows.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use gpui_kit::base::ElementExt;
use gpui_kit::prelude::*;
use gpui_kit::test::TestEventExt;
use gpui_kit::*;
use image::RgbaImage;
use tilework_gpui::{Mode, NamedTheme, Theme, kit, themes, tokens};

use super::components::{self, Draw, Sample};
use super::offscreen::Shot;
use super::{Gallery, MODES, SMALLEST, WINDOW};

// Higher than any sample, to find out how high each is.
const TALL: f32 = 4000.;
const SAMPLE_W: f32 = 640.;
// The highest window that can be drawn.
const MOST_H: Pixels = px(8000.);

/// One sample alone in a window.
struct Stage {
    sample: Sample,
    view: Option<AnyView>,
    // Where the sample starts, and where its picture ends.
    seen: Rc<Cell<(Point<Pixels>, Pixels)>>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawn = match self.sample.draw {
            Draw::Still(draw) => draw(window, cx),
            Draw::View(view) => {
                let view = self.view.get_or_insert_with(|| view(window, cx));
                view.clone().into_any_element()
            }
        };
        let seen = self.seen.clone();
        let sample = self
            .sample
            .sized(drawn)
            .on_prepaint(move |b, _, _| seen.set((b.origin, b.bottom() + tokens::SPACE_24)));
        let page = div().flex().justify_center().w_full().p(tokens::SPACE_24).child(sample);
        kit::root(&Theme::of(cx).c).items_start().child(page)
    }
}

// The gallery at a tab of the page `at`, in a window of this size.
fn open(at: usize, tab: usize, room: Size<Pixels>, mode: Mode) -> Shot<Gallery> {
    Shot::open(room, mode, move |window, cx| {
        let mut gallery = Gallery::new(window, cx);
        (gallery.at, gallery.tab) = (at, tab);
        gallery.mode = MODES.iter().position(|m| *m == mode).unwrap();
        gallery
    })
}

fn place(slug: &str) -> usize {
    let pages = components::Page::all();
    let at = pages.iter().position(|p| p.slug == slug);
    at.unwrap_or_else(|| panic!("no page is called {slug}"))
}

/// The gallery with the page `slug`, for the README.
pub fn write_window(slug: &str) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/gallery.png");
    open(place(slug), 0, WINDOW, Mode::Light).picture().save(file).unwrap();
}

/// The gallery with each tab of the page `slug`, in light and dark, to look at.
pub fn write_tabs(slug: &str, dir: &str) {
    let at = place(slug);
    std::fs::create_dir_all(dir).unwrap();
    for (i, tab) in components::Page::all()[at].tabs.iter().enumerate() {
        let tab = tab.name.to_lowercase().replace(' ', "-");
        for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
            let file = Path::new(dir).join(format!("{slug}-{tab}-{name}.png"));
            let mut shot = open(at, i, WINDOW, mode);
            shot.picture().save(file).unwrap();
            // Its foot, when it is longer than the window.
            let scroll = shot.cx.read_entity(&shot.view, |g, _| g.scroll.clone());
            if scroll.max_offset().y > px(0.) {
                scroll.scroll_to_bottom();
                let view = shot.view.clone();
                shot.act(move |_, cx| view.update(cx, |_, cx| cx.notify()));
                let file = Path::new(dir).join(format!("{slug}-{tab}-end-{name}.png"));
                shot.picture().save(file).unwrap();
            }
        }
    }
}

/// The gallery at the page `slug` in every theme, in light and dark, to look at.
pub fn write_themes(slug: &str, dir: &str) {
    let at = place(slug);
    std::fs::create_dir_all(dir).unwrap();
    for theme in themes::ALL {
        for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
            let mut shot = open(at, 0, WINDOW, mode);
            let view = shot.view.clone();
            shot.act(move |window, cx| {
                view.update(cx, |g, cx| {
                    g.theme = theme;
                    g.dress(window, cx);
                });
            });
            let file = Path::new(dir).join(format!("{slug}-{}-{name}.png", theme.id()));
            shot.picture().save(file).unwrap();
        }
    }
}

/// Each tab of the page `slug` from its top to its foot, as wide as in the smallest window, in light and dark.
pub fn write_narrow(slug: &str, dir: &str) {
    let at = place(slug);
    std::fs::create_dir_all(dir).unwrap();
    for (i, tab) in components::Page::all()[at].tabs.iter().enumerate() {
        let tab = tab.name.to_lowercase().replace(' ', "-");
        for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
            let mut shot = open(at, i, SMALLEST, mode);
            let below = shot.cx.read_entity(&shot.view, |g, _| g.scroll.max_offset().y);
            if below > px(0.) {
                let tall = (SMALLEST.height + below).min(MOST_H);
                shot = open(at, i, size(SMALLEST.width, tall), mode);
            }
            let file = Path::new(dir).join(format!("{slug}-{tab}-narrow-{name}.png"));
            shot.picture().save(file).unwrap();
        }
    }
}

/// The pictures of all pages, or of the ones named.
pub fn write(only: &[String]) {
    let pages = components::Page::all();
    let asked = pages
        .iter()
        .filter(|p| only.is_empty() || only.iter().any(|o| o == p.slug));
    for page in asked {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("docs/{}/images", page.kind));
        std::fs::create_dir_all(&dir).unwrap();
        for sample in page.samples {
            for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                let file = format!("{}-{}-{name}.png", page.slug, sample.name);
                picture(sample, mode, themes::ALL[0]).save(dir.join(file)).unwrap();
            }
        }
    }
}

/// The picture of each sample of the page `slug` in the theme `id`, to look at.
pub fn write_samples(id: &str, slug: &str, dir: &str) {
    let theme = themes::by_id(id).unwrap_or_else(|| panic!("no theme is called {id}"));
    std::fs::create_dir_all(dir).unwrap();
    for sample in components::Page::all()[place(slug)].samples {
        for (mode, name) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
            let file = format!("{slug}-{}-{id}-{name}.png", sample.name);
            picture(sample, mode, theme).save(Path::new(dir).join(file)).unwrap();
        }
    }
}

fn picture(sample: &Sample, mode: Mode, theme: NamedTheme) -> RgbaImage {
    let stage = |h: Pixels| {
        let sample = *sample;
        let seen = Rc::new(Cell::default());
        let told = seen.clone();
        let shot = Shot::open(size(px(SAMPLE_W), h), mode, move |window, cx| {
            theme.apply(cx);
            Theme::sync_components(window, cx);
            Stage {
                sample,
                view: None,
                seen,
            }
        });
        (shot, told.get())
    };
    let (_, (_, end)) = stage(px(TALL));
    let (mut shot, (corner, _)) = stage(end.max(px(sample.room)));
    for act in sample.acts {
        let keys = match act {
            components::Act::ShiftClick(..) => Modifiers::shift(),
            _ => Modifiers::default(),
        };
        let (x, y, button) = match *act {
            components::Act::Click(x, y) | components::Act::ShiftClick(x, y) => (x, y, Some(MouseButton::Left)),
            components::Act::RightClick(x, y) => (x, y, Some(MouseButton::Right)),
            components::Act::Hover(x, y) => (x, y, None),
            components::Act::Key(key) => {
                // The focus brings a tooltip only in the active window.
                shot.act(|window, _| window.activate_window());
                shot.act(move |window, cx| {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                });
                continue;
            }
        };
        let at = corner + point(px(x), px(y));
        shot.act(move |window, cx| {
            window.pointer_move(at, None, cx);
            window.change_modifiers(keys, cx);
            if let Some(button) = button {
                window.pointer_down(at, button, cx);
                window.pointer_up(at, button, cx);
            }
        });
    }
    shot.picture()
}
