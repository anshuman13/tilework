//! Whether a control shows that it is pressed, found in pictures drawn off screen in light and dark and with each accent.

use core::prelude::v1::test;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::ElementExt;
use gpui_kit::prelude::*;
use gpui_kit::test::TestEventExt;
use gpui_kit::*;
use image::RgbaImage;
use tilework_gpui::menu::{self, Entry};
use tilework_gpui::{
    Accordion, Button, Checkbox, Choices, Colors, FilePicker, IconButton, Link, Mode, Pagination, Palettes, Switch,
    Theme, code_block, kit, tokens,
};

use super::offscreen::Shot;
use super::rings::{LINE, Places, all, changed};

type Draw = fn(&Colors, &App) -> Vec<AnyElement>;

struct Parts(Draw, Places);

impl Render for Parts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        self.1.borrow_mut().clear();
        let parts = (self.0)(&c, cx).into_iter().map(|part| {
            let places = self.1.clone();
            div()
                .flex()
                .flex_col()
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

fn open(draw: Draw, high: f32, palettes: Palettes, mode: Mode) -> (Shot<Parts>, Vec<Bounds<Pixels>>) {
    let room = size(px(300.), px(high));
    let places = Places::default();
    let kept = places.clone();
    let shot = Shot::open(room, mode, move |window, cx| {
        Theme::set(palettes, cx);
        Theme::sync_components(window, cx);
        Parts(draw, places)
    });
    let found = kept.borrow().clone();
    (shot, found)
}

const AWAY: Point<Pixels> = point(px(295.), px(5.));

fn point_at(shot: &mut Shot<Parts>, at: Point<Pixels>) -> RgbaImage {
    shot.act(move |window, cx| {
        window.pointer_move(at, None, cx);
    });
    shot.picture()
}

fn press(shot: &mut Shot<Parts>, at: Point<Pixels>) -> RgbaImage {
    shot.act(move |window, cx| {
        window.pointer_down(at, MouseButton::Left, cx);
    });
    shot.picture()
}

fn let_go(shot: &mut Shot<Parts>) {
    shot.act(|window, cx| {
        window.pointer_move(AWAY, None, cx);
        window.pointer_up(AWAY, MouseButton::Left, cx);
    });
}

// Closes a menu, which opens as its button goes down.
fn escape(shot: &mut Shot<Parts>) {
    let_go(shot);
    shot.act(|window, cx| {
        window.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
    });
}

fn cut(picture: &RgbaImage, b: Bounds<Pixels>) -> RgbaImage {
    let [x, y, w, h] = [b.left(), b.top(), b.size.width, b.size.height].map(|v| f32::from(v) as u32 * LINE);
    image::imageops::crop_imm(picture, x, y, w, h).to_image()
}

// Whether some pixel of the two is far enough apart to see.
fn seen(a: &RgbaImage, b: &RgbaImage) -> bool {
    let far = |(a, b): (&image::Rgba<u8>, &image::Rgba<u8>)| (0..3).map(|i| a[i].abs_diff(b[i])).max() >= Some(8);
    a.pixels().zip(b.pixels()).filter(|p| far(*p)).count() > 50
}

fn others() -> Vec<Entry> {
    vec![Entry::new("Save a copy", "", |_, _| ())]
}

// The first part that opens a menu.
const MENUS: usize = 14;

#[test]
fn a_control_looks_different_while_it_is_pressed() {
    let draw: Draw = |c, cx| {
        vec![
            Button::new("primary", "Save").primary().into_any_element(),
            Button::new("danger", "Delete").danger().into_any_element(),
            Button::new("plain", "Edit").into_any_element(),
            Button::new("quiet", "Copy").quiet().into_any_element(),
            IconButton::new("pin", "Pin", "pinned").into_any_element(),
            IconButton::new("wrap", "Wrap", "word-wrap").on(true).into_any_element(),
            kit::primary("new", "New", "add", c).into_any_element(),
            kit::action("back", "Back", "arrow-left", c).into_any_element(),
            kit::button("share", "Share", c).into_any_element(),
            kit::icon_button("edit", "Edit", "edit", c).into_any_element(),
            kit::chip("chip", "Direct", false, c).into_any_element(),
            kit::card(c)
                .w(px(240.))
                .child(kit::stop(kit::row("oslo", c), c, cx))
                .into_any_element(),
            kit::card(c)
                .w(px(240.))
                .child(kit::more_row("older", "Older", c))
                .into_any_element(),
            // Its middle is the second page.
            Pagination::new("pages", 0, 3).into_any_element(),
            menu::more("more", others()).into_any_element(),
            menu::select("order", "Newest", Rc::new(others())).into_any_element(),
        ]
    };
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let (mut shot, places) = open(draw, 720., palettes, mode);
            assert_eq!(places.len(), 16);
            let rest = point_at(&mut shot, AWAY);
            for (i, place) in places.iter().enumerate() {
                let what = format!("{accent}, {mode:?}, part {i}");
                let hovered = point_at(&mut shot, place.center());
                let pressed = press(&mut shot, place.center());
                assert!(seen(&rest, &hovered), "{what}: no hover");
                assert!(seen(&hovered, &pressed), "{what}: pressed is as hovered");
                assert!(seen(&rest, &pressed), "{what}: pressed is as at rest");
                if i >= MENUS {
                    let [rest, hovered, pressed] = [&rest, &hovered, &pressed].map(|p| cut(p, *place));
                    assert!(seen(&rest, &hovered) && seen(&hovered, &pressed), "{what}");
                    escape(&mut shot);
                    continue;
                }
                let [l, t, r, b] = changed(&rest, &pressed).unwrap();
                let edge = |v: Pixels| (f32::from(v) * LINE as f32).round() as u32;
                let inside = l >= edge(place.left())
                    && t >= edge(place.top())
                    && r < edge(place.right())
                    && b < edge(place.bottom());
                assert!(inside, "{what}: something moved");
                let_go(&mut shot);
                assert_eq!(changed(&rest, &shot.picture()), None, "{what}: it stays pressed");
            }
        }
    }
}

#[test]
fn a_split_button_shows_which_part_is_pressed() {
    let draw: Draw = |_, _| {
        vec![
            Button::new("save", "Save")
                .primary()
                .others(others())
                .into_any_element(),
            Button::new("edit", "Edit").others(others()).into_any_element(),
        ]
    };
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let (mut shot, places) = open(draw, 160., palettes, mode);
            for (i, place) in places.iter().enumerate() {
                let arrow = place.right() - tokens::H_CONTROL;
                let at = point(place.right() - tokens::H_CONTROL / 2., place.center().y);
                let hovered = point_at(&mut shot, at);
                let pressed = press(&mut shot, at);
                let what = format!("{accent}, {mode:?}, part {i}");
                let main = Bounds::from_corners(place.origin, point(arrow, place.bottom()));
                let arrow = Bounds::from_corners(point(arrow, place.top()), place.bottom_right());
                assert!(seen(&cut(&hovered, arrow), &cut(&pressed, arrow)), "{what}");
                // Two borders lie on each other.
                let main = main.extend(Edges {
                    right: -tokens::LINE * 2.,
                    ..Edges::default()
                });
                assert!(
                    cut(&hovered, main) == cut(&pressed, main),
                    "{what}: the other part changed"
                );
                escape(&mut shot);
            }
        }
    }
}

// What the parts of `draw` show at rest, under the pointer and pressed is the same, in this width from their left.
fn shows_nothing(draw: Draw, width: Pixels) {
    for mode in [Mode::Light, Mode::Dark] {
        let (mut shot, places) = open(draw, 420., Palettes::default(), mode);
        for (i, place) in places.iter().enumerate() {
            let part = |p: RgbaImage| {
                let wide = place.size.width.min(width);
                cut(&p, Bounds::new(place.origin, size(wide, place.size.height)))
            };
            let rest = part(point_at(&mut shot, AWAY));
            assert!(
                rest == part(point_at(&mut shot, place.center())),
                "{mode:?}, part {i}: hover"
            );
            assert!(
                rest == part(press(&mut shot, place.center())),
                "{mode:?}, part {i}: pressed"
            );
            let_go(&mut shot);
        }
    }
}

#[test]
fn what_cannot_be_pressed_shows_nothing() {
    let draw: Draw = |c, _| {
        let off = |id: &'static str| Button::new(id, "Book").disabled(true);
        vec![
            off("plain").into_any_element(),
            off("primary").primary().into_any_element(),
            off("danger").danger().into_any_element(),
            off("quiet").quiet().into_any_element(),
            off("split").others(others()).into_any_element(),
            Button::new("loading", "Book").loading(true).into_any_element(),
            IconButton::new("pin", "Pin", "pinned")
                .disabled(true)
                .into_any_element(),
            kit::primary_off("new", "New", "add", c).into_any_element(),
            kit::icon_button_off("edit", "Edit", "edit", c).into_any_element(),
            Pagination::new("pages", 0, 3).disabled(true).into_any_element(),
        ]
    };
    // Without the tooltip and the turning ring, which come and go by themselves.
    shows_nothing(draw, px(8.));
}

#[test]
fn a_disabled_control_shows_nothing_under_the_pointer() {
    let draw: Draw = |_, _| {
        vec![
            Link::new("link", "Help").disabled(true).into_any_element(),
            Checkbox::new("check", "Terms", false).disabled(true).into_any_element(),
            Switch::new("switch", "Sync", false).disabled(true).into_any_element(),
            Choices::segments("segments", "Range", ["Day", "Week", "Year"], 0)
                .disabled(true)
                .into_any_element(),
            Choices::tabs("tabs", "Parts", ["Day", "Week", "Year"], 0)
                .disabled(true)
                .into_any_element(),
            FilePicker::new("files", "Tickets").disabled(true).into_any_element(),
            Accordion::new("parts").disabled_part("Baggage").into_any_element(),
        ]
    };
    shows_nothing(draw, px(420.));
}

#[test]
fn a_row_stays_as_it_is_while_a_button_in_it_is_pressed() {
    let draw: Draw = |c, cx| {
        let buttons: [(&str, AnyElement); 5] = [
            ("a", kit::icon_button("edit", "Edit", "edit", c).into_any_element()),
            ("b", kit::button("share", "Share", c).into_any_element()),
            ("c", IconButton::new("pin", "Pin", "pinned").into_any_element()),
            ("d", Button::new("copy", "Copy").quiet().into_any_element()),
            ("e", menu::button("e", Rc::new(others())).into_any_element()),
        ];
        let rows = buttons.map(|(id, button)| {
            let row = kit::row(id, c).w(px(240.)).justify_end().child(button);
            kit::stop(row, c, cx).on_click(|_, _, _| ()).into_any_element()
        });
        rows.into()
    };
    for (accent, palettes) in all() {
        for mode in [Mode::Light, Mode::Dark] {
            let (mut shot, places) = open(draw, 320., palettes, mode);
            for (i, row) in places.iter().enumerate() {
                let what = format!("{accent}, {mode:?}, row {i}");
                let at = point(row.right() - kit::ROW_PAD - px(8.), row.center().y);
                // Clear of the buttons, their tooltips and the menu.
                let clear = Bounds::new(row.origin, size(px(90.), row.size.height));
                let start = clear.center();
                let hovered = point_at(&mut shot, start);
                assert!(
                    seen(&cut(&hovered, clear), &cut(&press(&mut shot, start), clear)),
                    "{what}: no press"
                );
                let_go(&mut shot);
                let pointed = point_at(&mut shot, at);
                let pressed = press(&mut shot, at);
                assert!(cut(&hovered, clear) == cut(&pressed, clear), "{what}: the row changed");
                let button = Bounds::centered_at(at, size(px(16.), px(28.)));
                assert!(
                    seen(&cut(&pointed, button), &cut(&pressed, button)),
                    "{what}: the button did not"
                );
                escape(&mut shot);
            }
        }
    }
}

#[test]
fn the_copy_button_shows_a_check_for_two_seconds() {
    let draw: Draw = |c, _| {
        let block = |id: &'static str| code_block(id, "let trip = 4;", "rust", c).w(px(240.));
        let sign = |name, color| {
            div()
                .p(px(8.))
                .bg(c.surf_panel)
                .child(kit::icon(name, tokens::ICON, color))
        };
        vec![
            block("one").into_any_element(),
            sign("copy", c.fg_muted).into_any_element(),
            sign("check", c.ok).into_any_element(),
            // Clear of the tooltip of the first.
            block("two").into_any_element(),
        ]
    };
    for mode in [Mode::Light, Mode::Dark] {
        let (mut shot, places) = open(draw, 260., Palettes::default(), mode);
        let middle = |b: Bounds<Pixels>| Bounds::centered_at(b.center(), size(tokens::ICON, tokens::ICON));
        let inset = tokens::LINE + tokens::SPACE_8 + tokens::H_CONTROL / 2.;
        let [one, two] = [places[0], places[3]].map(|b| {
            let at = point(b.right() - inset, b.top() + inset);
            Bounds::centered_at(at, size(tokens::ICON, tokens::ICON))
        });
        let rest = point_at(&mut shot, AWAY);
        let [copy, check] = [places[1], places[2]].map(|b| cut(&rest, middle(b)));
        assert!(seen(&copy, &check));
        assert!(cut(&rest, one) == copy && cut(&rest, two) == copy, "{mode:?}: at rest");
        press(&mut shot, one.center());
        shot.act(move |window, cx| {
            window.pointer_up(one.center(), MouseButton::Left, cx);
            window.pointer_move(AWAY, None, cx);
        });
        let after = shot.picture();
        assert!(cut(&after, one) == check, "{mode:?}: no check");
        assert!(cut(&after, two) == copy, "{mode:?}: the other block changed");
        shot.cx.advance_clock(Duration::from_secs(2));
        shot.cx.run_until_parked();
        assert!(cut(&shot.picture(), one) == copy, "{mode:?}: the check stays");
    }
}
