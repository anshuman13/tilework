//! Whether the focus shows, found in pictures drawn off screen: each part that has a fill, in light and dark and with each
//! accent. Also whether the arrow of a sidebar group shows with it, whether an entry of a menu looks the same with keys as
//! without, and whether the lines of a chart are drawn as its legend shows them.

use core::prelude::v1::test;
use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::ElementExt;
use gpui_kit::component::slider::{SliderState, SliderValue};
use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::prelude::*;
use gpui_kit::test::TestEventExt;
use gpui_kit::*;
use image::RgbaImage;
use tilework_gpui::chart::{self, Series, Stroke};
use tilework_gpui::menu::{self, Entry};
use tilework_gpui::{
    Button, Field, IconButton, Mode, Pagination, Palettes, SideItem, Sidebar, Theme, contrast, kit, nav, tokens,
};

use super::offscreen::Shot;
use super::{ACCENTS, palettes};

// How many device pixels a line of 1px has.
pub const LINE: u32 = 2;

pub type Places = Rc<RefCell<Vec<Bounds<Pixels>>>>;

struct Parts {
    places: Places,
    asks: Option<bool>,
}

impl Render for Parts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        self.places.borrow_mut().clear();
        if let Some(deletes) = self.asks {
            let ask = kit::dialog(
                "ask",
                "Archive it?",
                "It stays in the list.",
                "Archive",
                |_, _, _| (),
                |_, _, _| (),
            );
            return kit::root(&c).child(if deletes { ask.deletes() } else { ask });
        }
        let other = || vec![Entry::new("Save a copy", "", |_, _| ())];
        let parts = [
            Button::new("primary", "Save").primary().into_any_element(),
            Button::new("danger", "Delete").danger().into_any_element(),
            kit::primary("kit", "New", "add", &c).into_any_element(),
            kit::chip("chip", "Direct", true, &c).into_any_element(),
            kit::toggle("on", "Sync", true, &c).into_any_element(),
            kit::toggle("off", "Sync", false, &c).into_any_element(),
            kit::seg_item("day", "Day", true, &c).into_any_element(),
            IconButton::new("wrap", "Wrap", "word-wrap").on(true).into_any_element(),
            Pagination::new("pages", 0, 1).into_any_element(),
            Button::new("split", "Save")
                .primary()
                .others(other())
                .into_any_element(),
            Button::new("drop", "Delete")
                .danger()
                .others(other())
                .into_any_element(),
        ];
        let parts = parts.into_iter().map(|part| {
            let places = self.places.clone();
            div()
                .flex()
                .flex_none()
                .child(part)
                .on_prepaint(move |b, _, _| places.borrow_mut().push(b))
        });
        let column = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(tokens::SPACE_8)
            .p(tokens::SPACE_24)
            .children(parts);
        kit::root(&c).child(column)
    }
}

fn open(palettes: Palettes, mode: Mode, asks: Option<bool>) -> (Shot<Parts>, Places) {
    let places = Places::default();
    let kept = places.clone();
    let shot = Shot::open(size(px(480.), px(480.)), mode, move |window, cx| {
        Theme::set(palettes, cx);
        Theme::sync_components(window, cx);
        Parts { places, asks }
    });
    (shot, kept)
}

fn tab<V: Render>(shot: &mut Shot<V>) {
    shot.act(|window, cx| {
        window.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
    });
}

// The left, top, right and bottom pixel of what differs.
pub fn changed(a: &RgbaImage, b: &RgbaImage) -> Option<[u32; 4]> {
    let differ = a.enumerate_pixels().filter(|(x, y, p)| *p != b.get_pixel(*x, *y));
    differ.fold(None, |all, (x, y, _)| {
        let [l, t, r, b] = all.unwrap_or([x, y, x, y]);
        Some([l.min(x), t.min(y), r.max(x), b.max(y)])
    })
}

fn ratio(a: &image::Rgba<u8>, b: &image::Rgba<u8>) -> f64 {
    let light = |p: &image::Rgba<u8>| {
        let [r, g, b] = [p[0], p[1], p[2]].map(|v| {
            let v = f64::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

// The ring is what came with the focus. Its lines at the top and the foot stand out from the fill between them, seen at
// some `tenths` of its width.
fn stands_out(before: &RgbaImage, after: &RgbaImage, tenths: u32, what: &str) -> [u32; 4] {
    let ring = changed(before, after).unwrap_or_else(|| panic!("{what}: no ring"));
    let [left, top, right, bottom] = ring;
    let x = left + (right - left) * tenths / 10;
    let line: Vec<_> = (top..=bottom)
        .filter(|y| before.get_pixel(x, *y) != after.get_pixel(x, *y))
        .collect();
    assert_eq!(line.len() as u32, 2 * LINE, "{what}: the lines are at {line:?}");
    let fill = before.get_pixel(x, line[0] + 2 * LINE);
    for y in line {
        let got = ratio(after.get_pixel(x, y), fill);
        assert!(got >= 3., "{what}: {got:.2} at {x}, {y} of {ring:?}");
    }
    ring
}

pub fn all() -> Vec<(String, Palettes)> {
    let own = Palettes::accents(rgb(0x8ec5ff).into(), rgb(0x1447e6).into());
    assert!([own.dark, own.light].iter().all(|c| contrast::check(c).is_empty()));
    let gallery = ACCENTS
        .iter()
        .enumerate()
        .map(|(i, name)| (name.to_string(), palettes(i)));
    gallery.chain([("own".to_owned(), own)]).collect()
}

#[test]
fn the_focus_shows_on_what_is_filled() {
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let (mut shot, places) = open(palettes, mode, None);
            let before = shot.picture();
            let room = places.borrow().clone();
            // The page before and after are off, and a split button has two stops.
            let stops = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9, 10, 10];
            for (stop, part) in stops.into_iter().enumerate() {
                tab(&mut shot);
                let what = format!("{accent}, {mode:?}, stop {stop}");
                // Clear of round corners and of the knob of a switch, which is at the left when it is off.
                let tenths = if part == 5 { 7 } else { 3 };
                let ring = stands_out(&before, &shot.picture(), tenths, &what);
                assert_eq!(*places.borrow(), room, "{what}: a part changed its size");
                let b = room[part];
                let [l, t, r, b] = [b.left(), b.top(), b.right(), b.bottom()].map(|v| f32::from(v) as u32 * LINE);
                assert!(
                    ring[0] >= l && ring[1] >= t && ring[2] < r && ring[3] < b,
                    "{what}: {ring:?} is not in {:?}",
                    [l, t, r, b]
                );
            }
        }
    }
}

#[test]
fn the_focus_shows_on_the_filled_button_of_a_dialog() {
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            for deletes in [false, true] {
                let (mut shot, _) = open(palettes, mode, Some(deletes));
                let before = shot.picture();
                // Cancel is the first.
                tab(&mut shot);
                tab(&mut shot);
                let what = format!("{accent}, {mode:?}, deletes: {deletes}");
                let [_, top, _, bottom] = stands_out(&before, &shot.picture(), 3, &what);
                let high = f32::from(tokens::H_CONTROL) as u32 * LINE;
                assert_eq!(bottom + 1 - top, high, "{what}");
            }
        }
    }
}

// Buttons that are off and say why, each on the page.
struct Off(Places);

impl Render for Off {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.0.borrow_mut().clear();
        let off = |id: &'static str| Button::new(id, "Book").tip("Choose the dates first").disabled(true);
        let pin = |id: &'static str| {
            IconButton::new(id, "Pin", "pinned")
                .tip("Pick a place first")
                .disabled(true)
        };
        let parts = [
            off("plain").into_any_element(),
            off("primary").primary().into_any_element(),
            off("danger").danger().into_any_element(),
            off("quiet").quiet().into_any_element(),
            pin("pin").into_any_element(),
            pin("pinned").on(true).into_any_element(),
        ];
        let parts = parts.into_iter().map(|part| {
            let places = self.0.clone();
            div()
                .flex()
                .flex_none()
                .child(part)
                .on_prepaint(move |b, _, _| places.borrow_mut().push(b))
        });
        // Far apart, so that a tooltip covers no other part.
        let column = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(tokens::SPACE_48)
            .p(tokens::SPACE_48)
            .children(parts);
        kit::root(&Theme::of(cx).c).child(column)
    }
}

#[test]
fn the_focus_shows_on_a_disabled_button_that_says_why() {
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let places = Places::default();
            let kept = places.clone();
            let mut shot = Shot::open(size(px(480.), px(560.)), mode, move |window, cx| {
                Theme::set(palettes, cx);
                Theme::sync_components(window, cx);
                Off(places)
            });
            let before = shot.picture();
            let room = kept.borrow().clone();
            for (part, b) in room.into_iter().enumerate() {
                tab(&mut shot);
                let after = shot.picture();
                let what = format!("{accent}, {mode:?}, part {part}");
                let [left, top, right, bottom] =
                    [b.left(), b.top(), b.right(), b.bottom()].map(|v| f32::from(v) as u32 * LINE);
                // Clear of the round corners and of the icon.
                let x = left + (right - left) * 3 / 10;
                let fill = before.get_pixel(x, top + 2 * LINE);
                let page = before.get_pixel(x, top - 2 * LINE);
                for y in [top, top + 1, bottom - 2, bottom - 1] {
                    let line = after.get_pixel(x, y);
                    for (beside, name) in [(fill, "fill"), (page, "page")] {
                        let got = ratio(line, beside);
                        assert!(got >= 3., "{what}: {got:.2} to the {name}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_click_shows_no_ring() {
    let (mut shot, places) = open(Palettes::default(), Mode::Light, None);
    let before = shot.picture();
    let parts = places.borrow()[..8].to_vec();
    for (i, part) in parts.into_iter().enumerate() {
        shot.act(move |window, cx| {
            window.pointer_move(part.center(), None, cx);
            window.pointer_down(part.center(), MouseButton::Left, cx);
            window.pointer_up(part.center(), MouseButton::Left, cx);
            window.pointer_move(point(px(470.), px(470.)), None, cx);
        });
        assert_eq!(changed(&before, &shot.picture()), None, "part {i}");
    }
}

struct Files(Entity<TreeState>);

impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tree = nav::tree(&self.0, |_, _| "folder").h(px(96.)).w(px(200.));
        kit::root(&Theme::of(cx).c).child(div().p(tokens::SPACE_24).child(tree))
    }
}

#[test]
fn the_focus_shows_on_a_row_of_a_tree() {
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let mut shot = Shot::open(size(px(300.), px(160.)), mode, move |window, cx| {
                Theme::set(palettes, cx);
                Theme::sync_components(window, cx);
                let items = ["Oslo", "Bergen", "Voss"].map(|name| TreeItem::new(name, name));
                let items: Vec<_> = items.into_iter().collect();
                Files(cx.new(|cx| TreeState::new(cx).items(items)))
            });
            // Pixels at the left edge and in the fill of a row, in the middle of its height.
            let (left, top) = (f32::from(tokens::SPACE_24) as u32, f32::from(tokens::SPACE_24) as u32);
            let high = f32::from(tokens::H_TREE) as u32;
            let at = |row: u32, x: u32| ((left + x) * LINE, (top + high * row + high / 2) * LINE);
            let before = shot.picture();
            // Nothing is chosen at first, and then the second row is.
            for (row, key) in [(0, "tab"), (1, "down")] {
                shot.act(move |window, cx| {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                });
                let after = shot.picture();
                let what = format!("{accent}, {mode:?}, row {row}");
                let [line, fill] = [0, 4].map(|x| {
                    let (x, y) = at(row, x);
                    (after.get_pixel(x, y), before.get_pixel(x, y))
                });
                assert_ne!(fill.0, fill.1, "{what}: no fill");
                for beside in [fill.0, line.1] {
                    let got = ratio(line.0, beside);
                    assert!(got >= 3., "{what}: {got:.2}");
                }
                let [_, t, _, b] = changed(&before, &after).unwrap();
                assert!(
                    t >= (top + high * row) * LINE && b < (top + high * (row + 1)) * LINE,
                    "{what}: more than one row"
                );
            }
            // The line goes with the mouse, and the row stays chosen.
            shot.act(|window, cx| window.pointer_move(point(px(290.), px(150.)), None, cx));
            let (after, (x, y), (beside, _)) = (shot.picture(), at(1, 0), at(1, 4));
            assert_eq!(after.get_pixel(x, y), after.get_pixel(beside, y), "{accent}, {mode:?}");
        }
    }
}

// A slider with one handle and one with two, apart and at the same place.
struct Sliders([Entity<SliderState>; 3]);

impl Render for Sliders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sliders = self.0.iter().map(|state| Field::slider("Price", state));
        let column = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(tokens::SPACE_24)
            .p(tokens::SPACE_24);
        kit::root(&Theme::of(cx).c).child(column.children(sliders))
    }
}

#[test]
fn the_focus_shows_on_each_handle_of_a_slider() {
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let mut shot = Shot::open(size(px(300.), px(240.)), mode, move |window, cx| {
                Theme::set(palettes, cx);
                Theme::sync_components(window, cx);
                let mut state = |value: SliderValue| cx.new(|_| SliderState::new().default_value(value));
                Sliders([state(40.0.into()), state((20., 60.).into()), state((50., 50.).into())])
            });
            let before = shot.picture();
            let mut rings = vec![];
            for stop in 0..5 {
                tab(&mut shot);
                let after = shot.picture();
                let what = format!("{accent}, {mode:?}, stop {stop}");
                let ring = changed(&before, &after).unwrap_or_else(|| panic!("{what}: no ring"));
                let [left, top, right, bottom] = ring;
                let size = f32::from(tokens::SPACE_16 + tokens::SPACE_2 * 2.) as u32 * LINE;
                // A handle may stand between two pixels.
                assert!((right + 1 - left).abs_diff(size) <= 1, "{what}: {ring:?}");
                assert!((bottom + 1 - top).abs_diff(size) <= 1, "{what}: {ring:?}");
                // Over and under the handle, against the page that was there.
                let x = (left + right) / 2;
                for y in [top + LINE, bottom - LINE] {
                    let got = ratio(after.get_pixel(x, y), before.get_pixel(x, y));
                    assert!(got >= 3., "{what}: {got:.2}");
                }
                rings.push(ring);
            }
            assert!(rings[1][2] < rings[2][0], "the lower handle comes first: {rings:?}");
            assert_eq!(rings[3], rings[4], "two at one place");
        }
    }
}

// A menu with icons, a tick and an entry that deletes. Those in `keys` have some.
struct Entries {
    keys: &'static [usize],
    icons: bool,
}

impl Render for Entries {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let icon = |name| if self.icons { name } else { "" };
        let entries = [
            Entry::new("Rename", icon("edit"), |_, _| ()),
            Entry::toggle("Pinned", self.icons, |_, _| ()),
            Entry::new("Delete", icon("trash"), |_, _| ()).danger(),
        ];
        let entries = entries
            .into_iter()
            .enumerate()
            .map(|(i, e)| if self.keys.contains(&i) { e.keys("f2") } else { e });
        kit::root(&Theme::of(cx).c).child(menu::on_right_click(
            "page",
            div().w(px(300.)).h(px(200.)),
            Rc::new(entries.collect()),
        ))
    }
}

fn left(picture: &RgbaImage) -> RgbaImage {
    image::imageops::crop_imm(picture, 0, 0, 120 * LINE, picture.height()).to_image()
}

#[test]
fn an_entry_with_keys_looks_as_the_others_do() {
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            for icons in [true, false] {
                let pictures = [&[][..], &[0, 1, 2], &[2]].map(|keys| {
                    let mut shot = Shot::open(size(px(300.), px(200.)), mode, move |window, cx| {
                        Theme::set(palettes, cx);
                        Theme::sync_components(window, cx);
                        Entries { keys, icons }
                    });
                    shot.act(|window, cx| {
                        let at = point(px(20.), px(20.));
                        window.pointer_move(at, None, cx);
                        window.pointer_down(at, MouseButton::Right, cx);
                        window.pointer_up(at, MouseButton::Right, cx);
                    });
                    // None is marked at first, then each in turn.
                    let mut found = vec![shot.picture()];
                    for _ in 0..3 {
                        shot.act(|window, cx| {
                            window.dispatch_keystroke(Keystroke::parse("down").unwrap(), cx);
                        });
                        found.push(shot.picture());
                    }
                    found
                });
                let [plain, others @ ..] = pictures;
                for step in 1..plain.len() {
                    assert!(plain[step - 1] != plain[step], "nothing is marked at {step}");
                }
                for (with, keys) in others.iter().zip(["all", "one"]) {
                    for (step, (a, b)) in plain.iter().zip(with).enumerate() {
                        // The keys make the menu wider, so its right side is left out.
                        let differs = changed(&left(a), &left(b));
                        assert_eq!(differs, None, "{accent}, {mode:?}, icons: {icons}, {keys}, step {step}");
                    }
                }
            }
        }
    }
}

// Four flat lines, of which the last may have a stroke of its own.
struct Lines {
    pointed: Entity<chart::Cursor>,
    own: Option<Stroke>,
}

impl Render for Lines {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let colors = [c.chart1, c.chart2, c.chart3, c.chart4];
        let mut lines: Vec<_> = (1..)
            .zip(colors)
            .map(|(n, color)| {
                let points = (1..=28).map(|day| (format!("2026-02-{day:02}"), f64::from(n)));
                Series::new(format!("Line {n}"), color, points)
            })
            .collect();
        if let Some(own) = self.own {
            let last = lines.remove(3);
            lines.push(last.stroke(own));
        }
        let chart = chart::chart("lines", &self.pointed, lines, chart::number_text);
        kit::root(&c).child(div().w_full().p(tokens::SPACE_24).child(chart))
    }
}

// How long the dashes and gaps are that a colour has in its first and its last row: the legend and the line.
fn dashes(picture: &RgbaImage, color: Hsla) -> [Vec<u32>; 2] {
    let color = Rgba::from(color);
    let color = [color.r, color.g, color.b].map(|v| v * 255.);
    let inked = |x: u32, y: u32| {
        let p = picture.get_pixel(x, y);
        (0..3).all(|i| (f32::from(p[i]) - color[i]).abs() < 12.)
    };
    let rows: Vec<Vec<bool>> = (0..picture.height())
        .map(|y| (0..picture.width()).map(|x| inked(x, y)).collect())
        .filter(|row: &Vec<bool>| row.contains(&true))
        .collect();
    [rows.first(), rows.last()].map(|row| {
        let row = row.expect("the colour is not in the picture");
        let runs: Vec<_> = row.chunk_by(|a, b| a == b).map(|run| run.len() as u32).collect();
        runs[1..runs.len() - 1].to_vec()
    })
}

#[test]
fn the_lines_of_a_chart_differ_without_their_colours() {
    for mode in [Mode::Light, Mode::Dark] {
        let drawn = |own| {
            let mut shot = Shot::open(size(px(640.), px(320.)), mode, move |_, cx| Lines {
                pointed: chart::cursor(cx),
                own,
            });
            let c = shot.cx.update(|cx| Theme::of(cx).c);
            let picture = shot.picture();
            [c.chart1, c.chart2, c.chart3, c.chart4].map(|color| {
                let [key, line] = dashes(&picture, color);
                assert!(line.len() >= key.len(), "{mode:?}: {key:?}, {line:?}");
                // The legend may start between two pixels.
                let same = key.iter().zip(&line).all(|(a, b)| a.abs_diff(*b) <= 1);
                assert!(same || line.len() == 1, "{mode:?}: {key:?}, {line:?}");
                line
            })
        };
        let four = drawn(None);
        assert_eq!(four[0].len(), 1, "the first is solid");
        let own = drawn(Some(Stroke::Dashed));
        assert_eq!(own[3], four[1], "{mode:?}: the last has the stroke it was given");
        for (i, a) in four.iter().enumerate() {
            for b in &four[i + 1..] {
                assert_ne!(a, b, "{mode:?}");
            }
        }
    }
}

// A sidebar with one closed group.
struct Groups;

impl Render for Groups {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let side = Sidebar::new("places", "Places")
            .folds()
            .group("Norway", [SideItem::new("oslo", "Oslo")]);
        kit::root(&Theme::of(cx).c).child(side)
    }
}

// How wide a sidebar is by itself.
const WIDE: Pixels = px(240.);

// The place of the arrow of the first heading, as pixels that are not the colour around them.
fn arrow(picture: &RgbaImage) -> Vec<(u32, u32)> {
    let at = |p: Pixels| f32::from(p) as u32 * LINE;
    let right = at(WIDE - tokens::LINE - tokens::SPACE_12 - tokens::SPACE_8);
    let (left, top) = (right - at(tokens::ICON), at(tokens::SPACE_12) + 2 * LINE);
    let bottom = at(tokens::SPACE_12 + tokens::H_NAV) - 2 * LINE;
    let beside = picture.get_pixel(left - 2 * LINE, (top + bottom) / 2);
    let spots = (left..right).flat_map(|x| (top..bottom).map(move |y| (x, y)));
    spots.filter(|(x, y)| picture.get_pixel(*x, *y) != beside).collect()
}

#[test]
fn the_focus_shows_the_arrow_of_a_sidebar_group() {
    for mode in [Mode::Light, Mode::Dark] {
        let mut shot = Shot::open(size(px(400.), px(200.)), mode, |_, _| Groups);
        assert_eq!(arrow(&shot.picture()), [], "{mode:?}, at rest");
        tab(&mut shot);
        let closed = arrow(&shot.picture());
        assert!(!closed.is_empty(), "{mode:?}, closed");
        let enter = |shot: &mut Shot<Groups>| {
            shot.act(|window, cx| {
                window.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
                let keystroke = Keystroke::parse("enter").unwrap();
                window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
            });
        };
        enter(&mut shot);
        let open = arrow(&shot.picture());
        assert!(!open.is_empty() && open != closed, "{mode:?}, open");
        enter(&mut shot);
        assert_eq!(arrow(&shot.picture()), closed, "{mode:?}, closed again");
        shot.act(|window, cx| {
            let at = point(px(320.), px(150.));
            window.pointer_move(at, None, cx);
            window.pointer_down(at, MouseButton::Left, cx);
            window.pointer_up(at, MouseButton::Left, cx);
        });
        assert_eq!(arrow(&shot.picture()), [], "{mode:?}, after a click elsewhere");
    }
}
