//! Whether every sample stands inside its place in the smallest window, found in the boxes and letters that are drawn.

use core::prelude::v1::test;
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::base::ElementExt;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::test::TestEventExt;
use gpui_kit::*;
use skrifa::instance::{LocationRef, Size as FontSize};
use skrifa::{FontRef, MetadataProvider};
use tilework_gpui::chart::{self, Series};
use tilework_gpui::menu::{self, Entry};
use tilework_gpui::table::{self, Column, Row, Sort};
use tilework_gpui::{
    Avatar, Banner, Breadcrumbs, Button, Choices, Colors, Divider, Field, IconButton, Modal, Mode, Moment, Pagination,
    Tag, Theme, Timeline, Toast, Toasts, Tone, avatars, kit, stat, status_bar, status_item, tokens, toolbar,
    window_bar,
};

use super::components::{Draw, Page, Sample};
use super::offscreen::Shot;
use super::rings::{LINE, changed};
use super::{Gallery, SMALLEST};

// The list of pages and its line, and the sides of the page and of the ground of a sample.
const LIST_W: Pixels = px(240.);
const PAGE_PAD: Pixels = tokens::SPACE_32;
const GROUND_PAD: Pixels = tokens::SPACE_24;
// Room beside a sample in its test, for what would stand out.
const BESIDE: Pixels = px(200.);

// What is wider than its place on purpose, and scrolls sideways: all columns of a board, all tabs, a line of code, all columns.
const SCROLLS: [(&str, &str); 8] = [
    ("page-layout", "board"),
    ("choosing-a-layout", "same"),
    ("board", "example"),
    ("tabs", "many"),
    ("code-block", "example"),
    ("code-block", "wide"),
    ("table", "example"),
    ("tables", "example"),
];
// A page with code between its texts.
const WITH_CODE: &str = "theming";

/// A sample as wide as in the smallest window. A line under every text shows where it runs.
struct Alone {
    sample: Sample,
    view: Option<AnyView>,
    wide: Pixels,
}

impl Render for Alone {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drawn = match self.sample.draw {
            Draw::Still(draw) => draw(window, cx),
            Draw::View(view) => {
                let view = self.view.get_or_insert_with(|| view(window, cx));
                view.clone().into_any_element()
            }
        };
        let place = div().relative().flex().flex_none().justify_center().w(self.wide);
        let place = place.child(self.sample.sized(drawn));
        kit::root(&Theme::of(cx).c)
            .items_start()
            .justify_center()
            .underline()
            .child(place)
    }
}

/// The gallery with a line under every text.
struct Lined(Entity<Gallery>);

impl Render for Lined {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().underline().child(self.0.clone())
    }
}

/// News with more buttons than the samples have, in a window as narrow as a side panel.
struct Crowded(Entity<Toasts>);

impl Render for Crowded {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let offline = Banner::new("offline", Tone::Warn, "You are offline")
            .text("Changes are saved on this device.")
            .button(Button::new("retry", "Try again"))
            .button(Button::new("work", "Work offline"))
            .on_close(|_, _, _| {});
        let new = Banner::new("new", Tone::Info, "The timetable changes on Sunday")
            .button(Button::new("see", "Show the changes"))
            .on_close(|_, _, _| {});
        let retry = kit::button("again", "Try again", &c);
        let undo = vec![
            kit::button("undo", "Undo", &c),
            kit::button("show", "Show the archive", &c),
        ];
        let note = kit::note("The trip was moved to the archive", c.fg, undo, &c);
        let parts = div().flex().flex_col().gap(tokens::SPACE_16).w_full();
        let parts = parts
            .child(offline)
            .child(new)
            .child(kit::failed("Could not load the trips: HTTP 500", Some(retry), &c))
            .child(div().relative().h(px(120.)).child(note));
        kit::root(&c)
            .items_start()
            .underline()
            .child(parts)
            .child(self.0.clone())
    }
}

/// What stands at the top and the foot of a pane, with more in it than the samples have.
struct Pane;

impl Render for Pane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let head = kit::heading("Notebooks", Some("Where your notes are kept".into()), &c)
            .child(kit::button("import", "Import notes", &c))
            .child(kit::primary("new", "New notebook", "add", &c));
        let section = kit::section("This week", &c)
            .child(kit::button("all", "Show the archive", &c))
            .child(kit::action("add", "Add", "add", &c));
        let steps = ["Trips", "Norway", "Oslo", "Day 2", "Hotels"];
        let path = steps
            .into_iter()
            .fold(Breadcrumbs::new("path"), |path, name| path.step(name, |_, _| ()));
        let views = ["Day", "Week", "Month", "Quarter", "Year"];
        let view = Choices::segments("view", "View", views, 1);
        let bar = |name: &'static str| {
            status_bar(&c)
                .child(status_item("saved", "Saved 14:02", "check", &c))
                .child(status_item("sync", "3 to send", "sync", &c).on_click(|_, _, _| ()))
                .child(status_item("place", name, "", &c))
                .child(div().flex_1())
                .child(status_item("zoom", "100%", "", &c).on_click(|_, _, _| ()))
        };
        let text = "The hotels you save while you plan a trip show up here, the nearest one first.";
        let parts = div().flex().flex_col().gap(tokens::SPACE_16).w_full();
        let parts = parts
            .child(head)
            .child(section)
            .child(path.here("Harbour view"))
            .child(kit::list(
                vec![kit::setting("Start with", None, view, &c).into_any_element()],
                kit::ROW_PAD,
                &c,
            ))
            .child(kit::empty_state(
                "home",
                "No hotels are saved for this trip yet",
                text,
                &c,
            ))
            .child(bar("Line 12, column 4"))
            .child(bar("Harbour view and the walk along the river to the old mill"));
        kit::root(&c).items_start().underline().child(parts)
    }
}

const LONG_NAME: &str = "Harbour view and the walk along the river to the old mill";
const LONG_WHEN: &str = "Wednesday 24 December, 11:30";

/// One part with more in it than the samples have, over the whole width of a pane.
struct Full(fn(&Colors) -> AnyElement);

impl Render for Full {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let part = div().w_full().child((self.0)(&c));
        kit::root(&c).items_start().underline().child(part)
    }
}

fn full_rows(c: &Colors) -> AnyElement {
    let tag = || Tag::new("state", "Waiting for payment").tone(Tone::Warn);
    let row = |id: &'static str, name: &'static str| {
        kit::row(id, c).child(kit::lines(name, Some("Four days with the family".into()), c))
    };
    let rows = vec![
        row("long", LONG_NAME)
            .child(tag())
            .child(kit::end("22 Dec", c.fg_muted)),
        row("short", "Oslo").child(tag()).child(kit::end("22 Dec", c.fg_muted)),
        row("when", LONG_NAME)
            .child(tag())
            .child(kit::end(LONG_WHEN, c.fg_muted)),
        row("meta", LONG_NAME)
            .child(tag())
            .child(kit::meta(LONG_WHEN, c.fg_muted)),
        row("pill", LONG_NAME)
            .child(kit::pill("Waiting for payment", c.ok))
            .child(kit::meta("3 nights", c.fg_muted)),
        row("both", LONG_NAME)
            .child(kit::pill("Waiting for payment", c.ok))
            .child(kit::meta(LONG_WHEN, c.fg_muted)),
    ];
    let rows = rows.into_iter().map(IntoElement::into_any_element).collect();
    kit::list(rows, kit::ROW_PAD, c).into_any_element()
}

fn full_toolbar(c: &Colors) -> AnyElement {
    let tool = |name: &'static str| IconButton::new(name, name, "edit");
    toolbar("tools", "Tools", c)
        .children(["Undo", "Redo", "Bold"].map(tool))
        .child(Divider::new().upright())
        .children(["List", "Link", "Picture"].map(tool))
        .child(Button::new("share", "Share"))
        .child(Button::new("export", "Export"))
        .into_any_element()
}

fn full_choice(c: &Colors) -> AnyElement {
    let mine = kit::button("mine", "Keep my version", c);
    let other = kit::button("other", "Take the new version", c);
    kit::changed("Call the hotel before noon and ask for a late dinner", mine, other, c).into_any_element()
}

fn full_chips(c: &Colors) -> AnyElement {
    let chips = [("Direct", true), (LONG_NAME, false), ("Refundable", false)];
    let chips = chips.map(|(name, on)| kit::chip(name, name, on, c));
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_8)
        .children(chips)
        .into_any_element()
}

fn full_bar(c: &Colors) -> AnyElement {
    window_bar(LONG_NAME, c)
        .child(IconButton::new("find", "Search", "search"))
        .child(IconButton::new("share", "Share", "edit"))
        .into_any_element()
}

/// The page numbers of a long list, over the whole width of a pane or `centred` beside nothing.
struct Paged {
    at: usize,
    pages: usize,
    centred: bool,
}

impl Render for Paged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = Pagination::new("pages", self.at, self.pages);
        let place = div().w_full().when(self.centred, |d| d.flex().justify_center());
        kit::root(&Theme::of(cx).c)
            .items_start()
            .underline()
            .child(place.child(row))
    }
}

const LONG_TEXT: &str = "Harbour view and the walk along the river to the old mill, and back over the hills by bus";

// One label in each control that has one, with the avatars last.
fn full_controls(c: &Colors) -> AnyElement {
    controls(LONG_TEXT, c)
}

fn short_controls(c: &Colors) -> AnyElement {
    controls("Oslo", c)
}

fn controls(text: &'static str, c: &Colors) -> AnyElement {
    let people = (0..12).map(|i| Avatar::new(format!("Kim Berg {i}")));
    let own = kit::segmented(
        [
            kit::seg_item("own", text, true, c),
            kit::seg_item("day", "Day", false, c),
        ],
        c,
    );
    let place = |part: AnyElement| div().flex().child(part);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(place(kit::button("button", text, c).into_any_element()))
        .child(place(kit::primary("primary", text, "add", c).into_any_element()))
        .child(kit::more_row("more", text, c))
        .child(place(menu::select("select", text, Rc::default()).into_any_element()))
        .child(place(
            menu::count("count", text.into(), "Who is here".into(), vec![], c.fg_muted).into_any_element(),
        ))
        .child(place(own.into_any_element()))
        .child(place(
            Choices::segments("view", "View", [text, "Day"], 0).into_any_element(),
        ))
        .child(place(avatars(people, 12, c).into_any_element()))
        .into_any_element()
}

/// A menu with a long text in each place, 8px inside the window.
struct Opened(bool);

impl Render for Opened {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = vec![
            Entry::new(LONG_TEXT, "edit", |_, _| ()).keys("f2").group(LONG_TEXT),
            Entry::new(LONG_TEXT, "copy", |_, _| ()),
            Entry::new("Copy", "copy", |_, _| ()).keys("f3"),
            Entry::new(LONG_TEXT, "trash", |_, _| ()).danger().keys("f4"),
        ];
        let button = menu::more("more", entries.clone());
        let head = div().flex().p(tokens::SPACE_8).when(self.0, |d| d.justify_end());
        let row = div().h(px(100.)).w_full();
        kit::root(&Theme::of(cx).c).items_start().underline().child(
            div()
                .w_full()
                .child(head.child(button))
                .child(menu::on_right_click("row", row, Rc::new(entries))),
        )
    }
}

// Alone and beside the title of a section, with a long and a short text.
fn full_links(c: &Colors) -> AnyElement {
    let link = |id: &'static str, text: &'static str| kit::more_link(id, text, c);
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(tokens::SPACE_16)
        .child(link("long", LONG_TEXT))
        .child(link("short", "All trips"))
        .child(kit::section("Trips", c).w_full().child(link("beside", LONG_TEXT)))
        .child(div().w_full().child(link("plain", LONG_TEXT)))
        .into_any_element()
}

/// A question or a dialog whose button has a long name.
struct Asks {
    modal: bool,
    act: &'static str,
}

impl Render for Asks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let part = if self.modal {
            Modal::new("ask", "Delete the stop?", |_, _, _| ())
                .child("Its bookings go with it.")
                .button(Button::new("no", "Cancel"))
                .button(Button::new("yes", self.act).danger())
                .into_any_element()
        } else {
            let text = "Its bookings go with it.";
            kit::dialog("ask", "Delete the stop?", text, self.act, |_, _, _| (), |_, _, _| ())
                .deletes()
                .into_any_element()
        };
        kit::root(&Theme::of(cx).c).items_start().underline().child(part)
    }
}

fn full_moments(_: &Colors) -> AnyElement {
    Timeline::new([
        Moment::new("Kim moved the trip to the second week of May").when(LONG_WHEN),
        Moment::new("Paid").when("11:30"),
    ])
    .into_any_element()
}

const SHOP: &str = "https://www.example.com/shops/";
const SHOP_END: &str = ".example.com and all its pages";

/// A field with something before and after a long value.
struct Beside {
    state: Entity<InputState>,
    number: bool,
    before: Option<fn(&Colors) -> AnyElement>,
    after: Option<fn(&Colors) -> AnyElement>,
}

impl Render for Beside {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let state = &self.state;
        let field = if self.number {
            Field::number("Page", state)
        } else {
            Field::text("Page", state)
        };
        let field = match self.before {
            Some(draw) => field.prefix(draw(&c)),
            None => field,
        };
        let field = match self.after {
            Some(draw) => field.suffix(draw(&c)),
            None => field,
        };
        kit::root(&c)
            .items_start()
            .underline()
            .child(div().w_full().child(field))
    }
}

type Side = Option<fn(&Colors) -> AnyElement>;

const TEXT_BEFORE: Side = Some(|_| SHOP.into_any_element());
const TEXT_AFTER: Side = Some(|_| SHOP_END.into_any_element());
const UNIT: Side = Some(|_| "kg".into_any_element());
const GLOBE: Side = Some(|c| kit::icon("globe", tokens::ICON, c.fg_muted).into_any_element());

fn fields(wide: f32, number: bool, before: Side, after: Side) -> Shot<Beside> {
    let room = size(px(wide), px(100.));
    let value = if number {
        "123456789012345678901234567890"
    } else {
        "harbour-view-and-the-walk-along-the-river-to-the-old-mill"
    };
    Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, move |window, cx| Beside {
        state: cx.new(|cx| InputState::new(window, cx).default_value(value)),
        number,
        before,
        after,
    })
}

const LONG_COLUMNS: &[Column] = &[
    Column::first("Name of the hotel or the cabin and where it stands", "name"),
    Column::new("Price of all the nights together", "price", px(90.)),
    Column::new("Changed since last year", "change", px(90.)),
    Column::new("Free rooms this week", "", px(90.)),
];

/// A table with a long text in each place.
struct LongTable(Sort);

impl Render for LongTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = move |i: usize, _: &mut Window, _: &mut App| Row {
            frame: kit::row(i, &c),
            cells: vec![
                kit::cut("Harbour view and the walk along the river to the old mill").into_any_element(),
                table::number("1,234,567,890.00", c.fg_strong, None, &c),
                table::number("3", c.fg_strong, Some("1,234,567 more than last year".into()), &c),
                table::number("12", c.fg_strong, None, &c),
            ],
        };
        let table = table::table("long", LONG_COLUMNS, self.0, |_, _, _| (), 2, rows);
        kit::root(&c)
            .items_start()
            .underline()
            .child(div().w_full().child(table))
    }
}

/// A chart under some room, with a value for each day of its lines.
struct Charted {
    pointed: Entity<chart::Cursor>,
    lines: Vec<Vec<f64>>,
    within: (f64, f64),
    log: bool,
    marks: bool,
    // A line under every text.
    lined: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl Render for Charted {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let names = [LONG_NAME, "The way back over the hills, with a stop at the old mill"];
        let lines = self.lines.iter().zip(names).zip([c.chart1, c.chart2]);
        let lines = lines.map(|((values, name), color)| {
            let day = |(i, v): (usize, &f64)| (format!("2026-03-{:02}", i + 1), *v);
            Series::new(name, color, values.iter().enumerate().map(day))
        });
        let marks = [("2026-03-05", true), ("2026-03-08", false)].map(|(day, up)| (day.to_owned(), up));
        let (lo, hi) = self.within;
        let chart = chart::chart("chart", &self.pointed, lines.collect(), chart::number_text)
            .within(lo, hi)
            .log(self.log)
            .marks(marks.into_iter().filter(|_| self.marks));
        let bounds = self.bounds.clone();
        let place = div().w_full().child(chart).on_prepaint(move |b, _, _| bounds.set(b));
        kit::root(&c)
            .items_start()
            .when(self.lined, |d| d.underline())
            .child(place.mt(px(100.)))
    }
}

// The boxes and texts that show left of `from` or right of `to`, and those that are cut at a side.
fn outside(window: &Window, from: Pixels, to: Pixels, scrolls: bool) -> Vec<String> {
    let scale = window.scale_factor();
    let sides = |b: Bounds<ScaledPixels>| (b.left().as_f32() / scale, b.right().as_f32() / scale);
    // GPUI draws a round box in pieces, each with a clip of its own. Together they are what shows of the box.
    let mut boxes: Vec<(Bounds<ScaledPixels>, Bounds<ScaledPixels>)> = vec![];
    for quad in window.painted_quads() {
        if quad.border_color.a == 0. && quad.background.is_transparent() {
            continue;
        }
        let clip = quad.content_mask.bounds;
        match boxes.iter_mut().find(|(b, _)| *b == quad.bounds) {
            Some((_, seen)) => *seen = seen.union(&clip),
            None => boxes.push((quad.bounds, clip)),
        }
    }
    let lines = window.painted_underlines().into_iter();
    let texts = lines.map(|line| ("text", (line.bounds, line.content_mask.bounds)));
    let boxes = boxes.into_iter().map(|b| ("box", b));
    let (from, to) = (from.as_f32() - 1., to.as_f32() + 1.);
    let all = window.viewport_size().width.as_f32();
    boxes
        .chain(texts)
        .filter_map(|(kind, (part, clip))| {
            let ((left, right), (clip_left, clip_right)) = (sides(part), sides(clip));
            // The ground of the window, and the line at one side of a box, which is a piece of it.
            if left <= 0. && right >= all || clip_right - clip_left <= 2. {
                return None;
            }
            let out = left.max(clip_left) < from || right.min(clip_right) > to;
            let cut = !scrolls && (left < clip_left - 1. || right > clip_right + 1.);
            let top = part.top().as_f32() / scale;
            (out || cut).then(|| format!("a {kind} at {left}..{right}, {top} down, seen in {clip_left}..{clip_right}"))
        })
        .collect()
}

// The sample alone, with the width of its place.
fn alone(sample: &Sample) -> (Shot<Alone>, Pixels) {
    let sample = *sample;
    let column = SMALLEST.width - LIST_W - PAGE_PAD * 2.;
    let wide = if sample.bare { column } else { column - GROUND_PAD * 2. };
    let room = size(wide + BESIDE * 2., px(2000.));
    let shot = Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, move |_, _| Alone {
        sample,
        view: None,
        wide,
    });
    (shot, wide)
}

#[test]
fn every_sample_stands_in_its_place_in_the_smallest_window() {
    let mut wrong = vec![];
    for page in Page::all() {
        for sample in page.samples {
            let (mut shot, wide) = alone(sample);
            let scrolls = SCROLLS.contains(&(page.slug, sample.name));
            shot.act(|window, _| {
                for part in outside(window, BESIDE, BESIDE + wide, scrolls) {
                    wrong.push(format!("{} {}: {part}", page.slug, sample.name));
                }
            });
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn news_with_long_buttons_stands_in_a_narrow_window() {
    for wide in [240., 300., 420., 640.] {
        let room = size(px(wide), px(700.));
        let mut shot = Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, |_, cx| {
            Crowded(cx.new(|cx| {
                let mut toasts = Toasts::default();
                let toast = Toast::new("The trip to Oslo was moved to the archive");
                toasts.push(toast.action("Show the archive", |_, _| ()), cx);
                toasts
            }))
        });
        shot.act(|window, _| {
            let wrong = outside(window, px(0.), px(wide), false);
            assert!(wrong.is_empty(), "{wide}: {}", wrong.join("\n"));
        });
    }
}

#[test]
fn heads_paths_and_bars_stand_in_a_narrow_pane() {
    for wide in [240., 300., 420., 640.] {
        let room = size(px(wide), px(900.));
        let mut shot = Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, |_, _| Pane);
        shot.act(|window, _| {
            let wrong = outside(window, px(0.), px(wide), false);
            assert!(wrong.is_empty(), "{wide}: {}", wrong.join("\n"));
        });
    }
}

fn full(part: fn(&Colors) -> AnyElement, wide: f32) -> Shot<Full> {
    let room = size(px(wide), px(400.));
    Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, move |_, _| Full(part))
}

#[test]
fn rows_tools_and_choices_stand_in_a_narrow_pane() {
    let parts = [
        full_rows,
        full_toolbar,
        full_choice,
        full_chips,
        full_moments,
        full_controls,
        full_links,
    ];
    for wide in (240..=640).step_by(20) {
        let wide = wide as f32;
        for (i, part) in parts.into_iter().enumerate() {
            full(part, wide).act(|window, _| {
                let wrong = outside(window, px(0.), px(wide), false);
                assert!(wrong.is_empty(), "{i} at {wide}: {}", wrong.join("\n"));
            });
        }
    }
}

#[test]
fn a_long_label_leaves_room_for_what_follows_it() {
    let end = |wide: f32, part| {
        let texts = lines(&mut full(part, wide));
        texts.into_iter().map(|line| *line.last().unwrap()).collect::<Vec<_>>()
    };
    for wide in (240..=640).step_by(20) {
        let wide = wide as f32;
        let ends = end(wide, full_controls);
        // The arrow of the row and that of the select, with the space at their sides.
        for (i, after) in [(2, 12. + 4. + 14.), (3, 12. + 4. + 10.)] {
            let (left, right) = ends[i];
            assert!(right <= wide - after + 1., "{i}: {left}..{right} at {wide}");
            assert!(right - left > 120., "{i}: {left}..{right} at {wide}");
        }
        // The letters of each avatar, and how many more people there are.
        let faces = lines(&mut full(full_controls, wide)).pop().unwrap().len();
        let whole = 12. * 32. - 11. * 8.;
        assert!(if wide < whole { faces < 12 } else { faces == 12 }, "{faces} at {wide}");
        assert!(faces >= 8, "{faces} at {wide}");
        // Short ones stand as in a wide pane.
        assert_eq!(end(wide, short_controls)[..7], end(800., short_controls)[..7], "{wide}");
    }
}

#[test]
fn a_long_link_keeps_its_arrow() {
    // The arrow with its gap, and the side of the link.
    let after = 12. + 4. + 4.;
    for wide in (240..=640).step_by(20) {
        let wide = wide as f32;
        let texts: Vec<_> = lines(&mut full(full_links, wide)).into_iter().flatten().collect();
        let [long, short, title, beside, plain] = texts[..] else {
            panic!("{texts:?} at {wide}")
        };
        for (left, right) in [long, beside, plain] {
            assert!(right <= wide - after + 1. && right - left > 180., "{texts:?} at {wide}");
        }
        assert!(short.1 - short.0 > 40. && title.0 == 0., "{texts:?} at {wide}");
    }
}

#[test]
fn a_question_with_a_long_button_stands_in_a_narrow_window() {
    let act = "Delete Harbour view and the walk along the river";
    for wide in (240..=640).step_by(20) {
        let room = size(px(wide as f32), px(400.));
        for modal in [false, true] {
            let view = move |_: &mut Window, _: &mut Context<Asks>| Asks { modal, act };
            let mut shot = Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, view);
            shot.act(|window, _| {
                let wrong = outside(window, px(0.), room.width, false);
                assert!(wrong.is_empty(), "{modal} at {wide}: {}", wrong.join("\n"));
            });
        }
    }
}

#[test]
fn a_menu_with_long_texts_stands_in_a_narrow_window() {
    let (from, below) = (f32::from(tokens::SPACE_8), 90.);
    for wide in [240., 300., 420., 640.] {
        let end = wide - from;
        let ways = [
            (false, MouseButton::Left, (20., 20.)),
            (true, MouseButton::Left, (wide - 20., 20.)),
            (false, MouseButton::Right, (20., below)),
            (false, MouseButton::Right, (wide - 20., below)),
        ];
        for (right, button, (x, y)) in ways {
            let room = size(px(wide), px(500.));
            let letters = Arc::new(Letters::new());
            let mut shot = Shot::open_with(letters, room, Mode::Light, move |_, _| Opened(right));
            shot.act(|window, cx| {
                let at = point(px(x), px(y));
                window.pointer_move(at, None, cx);
                window.pointer_down(at, button, cx);
                window.pointer_up(at, button, cx);
            });
            let what = format!("{button:?} at {x} in {wide}");
            shot.act(|window, _| {
                let wrong = outside(window, px(from), px(end), false);
                assert!(wrong.is_empty(), "{what}: {}", wrong.join("\n"));
            });
            // The name of the group, and the entries, of which three have a shortcut in smaller letters.
            let texts: Vec<_> = lines(&mut shot).into_iter().flatten().collect();
            let starts = texts.iter().map(|text| text.0).fold(wide, f32::min);
            // The line of a label and that of its shortcut can come in any order.
            let (labels, keys): (Vec<_>, Vec<_>) = texts.iter().copied().partition(|text| text.0 < starts + 1.);
            let ([group, long, plain, copy, last], [keys, copy_keys, last_keys]) = (&labels[..], &keys[..]) else {
                panic!("{what}: {texts:?}")
            };
            for (label, keys) in [(long, keys), (copy, copy_keys), (last, last_keys)] {
                let whole = keys.1 - keys.0 > 8. && keys.1 <= end - 11.;
                assert!(whole && label.1 <= keys.0 - 23., "{what}: {label:?} {keys:?}");
            }
            for label in [group, long, plain, last] {
                assert!(label.1 - label.0 > 100. && label.1 <= end - 11., "{what}: {label:?}");
            }
        }
    }
}

// A view as wide as a pane, in a window that finds a button by its name, with the widths of the real fonts.
fn told<V: Render>(wide: f32, view: V) -> (Entity<V>, &'static mut VisualTestContext) {
    let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(Letters::new()));
    let window = cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
        open_window(WindowOptions::default(), cx, move |_, cx| cx.new(|_| view))
    });
    let (handle, view) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, &cx).into_mut();
    cx.simulate_resize(size(px(wide), px(100.)));
    (view, cx)
}

// The left and right of these buttons if they are drawn. Each has to be whole and in view, after the one before it.
fn whole(names: &[&'static str], wide: f32, cx: &mut VisualTestContext) -> Vec<Option<(f32, f32)>> {
    cx.run_until_parked();
    cx.update(|window, _| {
        let wrong = outside(window, px(0.), px(wide), false);
        assert!(wrong.is_empty(), "{wide}: {}", wrong.join("\n"));
    });
    let mut from = 0.;
    let each = names.iter().map(|name| {
        let b = cx.debug_bounds(name)?;
        let (left, right) = (f32::from(b.left()), f32::from(b.right()));
        let whole = right - left >= f32::from(tokens::H_CONTROL);
        assert!(
            whole && left >= from && right <= wide,
            "{name} at {left}..{right} in {wide}"
        );
        from = right;
        Some((left, right))
    });
    each.collect()
}

#[test]
fn page_numbers_keep_both_buttons_in_view_and_in_place() {
    for (pages, centred) in [(10, false), (10, true), (4000, false), (4000, true)] {
        let last = pages - 1;
        for wide in (240..=640).step_by(20) {
            let wide = wide as f32;
            let (view, cx) = told(wide, Paged { at: 0, pages, centred });
            let mut places = None;
            for at in [0, 1, 2, 3, 4, pages / 2, last - 4, last - 3, last - 2, last - 1, last] {
                view.update(cx, |paged, cx| {
                    paged.at = at;
                    cx.notify();
                });
                let what = format!("{at} of {pages} at {wide}");
                // Each page that could show, and which of them are the first, this one and the last.
                let mut shown = [0, 1, 2, 3, 4, last - 4, last - 3, last - 2, last - 1, last].to_vec();
                shown.extend(at.saturating_sub(2)..=(at + 2).min(last));
                shown.sort_unstable();
                shown.dedup();
                let page = |i: &usize| &*format!("Page {}", i + 1).leak();
                let mut names = vec!["Previous page"];
                names.extend(shown.iter().map(page));
                names.push("Next page");
                let buttons = whole(&names, wide, cx);
                let has = |i: usize| buttons[shown.iter().position(|s| *s == i).unwrap() + 1].is_some();
                assert!(has(at), "{what}: {buttons:?}");
                assert!(wide < 300. || has(0) && has(last), "{what}: {buttons:?}");
                let ends = (buttons[0].expect(&what), buttons.last().unwrap().expect(&what));
                assert_eq!(*places.get_or_insert(ends), ends, "{what}");
            }
        }
    }
}

#[test]
fn a_long_title_leaves_the_buttons_of_a_window_bar_in_view() {
    for wide in (240..=640).step_by(20) {
        let wide = wide as f32;
        let (_, cx) = told(wide, Full(full_bar));
        let buttons = whole(&["Search", "Share"], wide, cx);
        let (search, _) = buttons[0].unwrap();
        assert!(buttons[1].is_some(), "{wide}");
        let title: Vec<_> = lines(&mut full(full_bar, wide)).into_iter().flatten().collect();
        let [(left, right)] = title[..] else {
            panic!("{title:?} at {wide}")
        };
        assert!(right - left > 40. && right <= search + 0.5, "{title:?} at {wide}");
    }
}

#[test]
fn the_title_of_a_row_keeps_its_room() {
    let start = f32::from(kit::ROW_PAD + tokens::LINE);
    let gap = f32::from(tokens::SPACE_12);
    for wide in (240..=640).step_by(20) {
        // The title, the line under it, the tag and the end of each row, from the left.
        let mut shot = full(full_rows, wide as f32);
        let mut texts: Vec<_> = lines(&mut shot).into_iter().flatten().collect();
        assert_eq!(texts.len(), 24, "{wide}");
        for (row, texts) in texts.chunks_mut(4).enumerate() {
            texts.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert!((texts[0].0 - start).abs() < 1. && (texts[1].0 - start).abs() < 1.);
            // The text of the tag starts after its side.
            let room = texts[2].0 - f32::from(tokens::SPACE_8) - gap - start;
            // "Oslo" is whole.
            let least = if row == 1 { 29. } else { 96. };
            assert!(room >= least - 1., "{room} for the title of row {row} at {wide}");
        }
    }
}

#[test]
fn the_value_of_a_field_keeps_its_room() {
    // What stands before and after, and how many units are among them.
    let cases: [(Side, Side, usize); 8] = [
        (None, None, 0),
        (GLOBE, UNIT, 1),
        (TEXT_BEFORE, None, 0),
        (None, TEXT_AFTER, 0),
        (TEXT_BEFORE, TEXT_AFTER, 0),
        (TEXT_BEFORE, UNIT, 1),
        (GLOBE, TEXT_AFTER, 0),
        (UNIT, GLOBE, 1),
    ];
    for wide in (240..=640).step_by(20) {
        let wide = wide as f32;
        for number in [false, true] {
            for (i, (before, after, units)) in cases.into_iter().enumerate() {
                let what = format!("{i} at {wide}, number {number}");
                let mut shot = fields(wide, number, before, after);
                let state = shot.cx.read_entity(&shot.view, |f, _| f.state.clone());
                let value = shot.cx.read_entity(&state, |s, _| s.input_bounds());
                let (left, right) = (f32::from(value.left()), f32::from(value.right()));
                assert!(right - left >= 95.5, "{what}: {left}..{right}");
                let mut unit = 0;
                shot.act(|window, _| {
                    // The value scrolls in its place, and the rest is whole or has an ellipsis.
                    let wrong = outside(window, px(0.), px(wide), true);
                    assert!(wrong.is_empty(), "{what}: {}", wrong.join("\n"));
                    let scale = window.scale_factor();
                    for text in window.painted_underlines() {
                        let from = text.bounds.left().as_f32() / scale;
                        let to = from + text.bounds.size.width.as_f32() / scale;
                        // The label stands above.
                        let label = text.bounds.bottom().as_f32() / scale < f32::from(value.top());
                        if label || from >= left - 0.5 && from < right || from < left && to > right {
                            continue;
                        }
                        assert!(to <= left + 0.5 || from >= right - 0.5, "{what}: {from}..{to}");
                        // "kg" is about 16 wide.
                        unit += usize::from((14. ..18.).contains(&(to - from)));
                    }
                });
                assert!(unit >= units, "{what}: the unit is cut");
            }
        }
    }
}

fn full_stats(c: &Colors) -> AnyElement {
    let change = |text: &str| Some((text.to_owned(), Tone::Neutral));
    let row = |first: &'static str, second: &'static str| {
        div()
            .flex()
            .gap(tokens::SPACE_24)
            .child(stat("Oslo", first, change("6 more"), c).flex_1())
            .child(stat("Bergen", second, None, c).flex_1())
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(row("1,234,567,890.00", "9,876,543,210.00"))
        .child(row("8,200", "1,234,567,890.00"))
        .child(row("8,200", "4,700"))
        .into_any_element()
}

#[test]
fn a_large_number_of_a_stat_stays_on_one_line_in_its_place() {
    let gap = f32::from(tokens::SPACE_24);
    for wide in (240..=640).step_by(10) {
        let wide = wide as f32;
        let half = (wide - gap) / 2.;
        let lines = lines(&mut full(full_stats, wide));
        let texts: Vec<_> = lines.into_iter().flatten().collect();
        // Two names, two numbers and one change in each of three rows.
        assert_eq!(texts.len(), 15, "{texts:?} at {wide}");
        for (left, right) in texts {
            let from = if left < half { 0. } else { half + gap };
            let inside = (left - from).abs() < 1. && right <= from + half + 0.5;
            assert!(inside, "{left}..{right} at {wide}");
        }
    }
}

#[test]
fn the_title_of_a_moment_keeps_its_room() {
    for wide in (240..=640).step_by(20) {
        let mut shot = full(full_moments, wide as f32);
        let lines = lines(&mut shot);
        let start = lines[0][0].0;
        // The time is beside the title, or on a line of its own under it.
        let beside = lines.iter().flatten().find(|(left, _)| *left > start + 1.).unwrap().0;
        let own = lines.iter().filter(|line| line.len() == 1).count();
        assert!(own > 0 || beside >= start + 160., "{lines:?} at {wide}");
        assert!(beside >= start + 160. - 1. || own >= 2, "{lines:?} at {wide}");
    }
}

// How high the part of a chart with its lines is, and the dates under it.
const PLOT_H: f32 = 180.;
const DATES_H: f32 = 24.;

// The chart with the pointer at the fifth of its nine days when it is `pointed`, and the top of its plot.
fn charted(
    wide: f32,
    mode: Mode,
    lines: &[Vec<f64>],
    (within, log): ((f64, f64), bool),
    (pointed, marks): (bool, bool),
) -> (Shot<Charted>, f32) {
    let bounds = Rc::new(Cell::default());
    let (lines, kept) = (lines.to_vec(), bounds.clone());
    let room = size(px(wide), px(500.));
    let mut shot = Shot::open_with(Arc::new(Letters::new()), room, mode, move |_, cx| Charted {
        pointed: chart::cursor(cx),
        lines,
        within,
        log,
        marks,
        lined: false,
        bounds,
    });
    // The day in the legend can take a line of its own.
    let top = || f32::from(kept.get().bottom()) - DATES_H - PLOT_H;
    if pointed {
        // The values at the right take about 40.
        let middle = point(px((wide - 40.) / 2.), px(top() + 90.));
        shot.act(move |window, cx| window.pointer_move(middle, None, cx));
        let day = shot
            .cx
            .read_entity(&shot.view, |c, cx| c.pointed.read(cx).day())
            .unwrap();
        assert!(chart::day_text(day).starts_with("5 "), "{}", chart::day_text(day));
    }
    let top = top();
    (shot, top)
}

const HELD: ((f64, f64), bool) = ((1., 100.), false);
const HELD_LOG: ((f64, f64), bool) = ((1., 100.), true);
const CALM: [f64; 9] = [20., 30., 40., 50., 60., 50., 40., 30., 20.];

#[test]
fn a_chart_draws_nothing_outside_its_plot() {
    let above = [20., 30., 40., 180., 180., 180., 40., 1e9, 20.].to_vec();
    let below = [20., 30., 40., -80., -80., -80., 40., -1e9, 20.].to_vec();
    let (calm, all) = (CALM.to_vec(), vec![180.; 9]);
    let cases = [
        vec![above.clone()],
        vec![below.clone()],
        vec![all],
        vec![above.clone(), calm.clone()],
        vec![calm.clone(), below.clone()],
        vec![above, below],
    ];
    for mode in [Mode::Light, Mode::Dark] {
        for scale in [HELD, HELD_LOG] {
            for how in [(false, false), (true, false), (false, true), (true, true)] {
                for (i, lines) in cases.iter().enumerate() {
                    let same = vec![calm.clone(); lines.len()];
                    let (mut inside, top) = charted(420., mode, &same, scale, how);
                    let (mut shot, at) = charted(420., mode, lines, scale, how);
                    assert_eq!(top, at);
                    let (a, b) = (inside.picture(), shot.picture());
                    // The numbers in the legend differ, but no text is drawn.
                    let what = format!("{i} {mode:?} {scale:?} {how:?}");
                    let [_, first, _, last] = changed(&a, &b).unwrap_or_else(|| panic!("{what}: nothing shows"));
                    let (from, to) = ((top - 1.) * LINE as f32, (top + PLOT_H + 1.) * LINE as f32);
                    let seen = first as f32 >= from.floor() && (last as f32) < to.ceil();
                    assert!(seen, "{what}: {first}..{last}, not in {from}..{to}");
                }
            }
        }
    }
}

#[test]
fn an_arrow_shows_where_a_line_goes_past_the_edge() {
    let drawn = |value: f64, how| {
        let (mut shot, top) = charted(420., Mode::Light, &[vec![value; 9]], HELD, how);
        let color = Rgba::from(shot.cx.update(|cx| Theme::of(cx).c.chart1));
        let color = [color.r, color.g, color.b].map(|v| v * 255.);
        let picture = shot.picture();
        let inked = |p: &image::Rgba<u8>| (0..3).all(|i| (f32::from(p[i]) - color[i]).abs() < 12.);
        let rows = picture.enumerate_pixels().filter(|(_, _, p)| inked(p));
        let rows: Vec<f32> = rows.map(|(_, y, _)| y as f32 / LINE as f32 - top).collect();
        assert!(!rows.is_empty(), "{value} {how:?}: no arrow");
        rows
    };
    for how in [(false, false), (true, false), (true, true)] {
        assert!(drawn(180., how).iter().all(|y| (0. ..10.).contains(y)));
        let foot = PLOT_H - 10.;
        assert!(drawn(-80., how).iter().all(|y| (foot..PLOT_H).contains(y)));
    }
}

#[test]
fn a_log_chart_keeps_the_ends_it_was_given() {
    let drawn = |values: &[f64], within, log| {
        let (mut shot, _) = charted(420., Mode::Light, &[values.to_vec()], (within, log), (false, false));
        shot.picture()
    };
    // The value lines and the line stand elsewhere on an even scale.
    let log = drawn(&CALM, (1., 100.), true);
    assert!(changed(&log, &drawn(&CALM, (1., 100.), false)).is_some());
    assert!(changed(&log, &drawn(&CALM, (0.1, 1000.), true)).is_some());
    // An end at 0 has no place on it.
    let even = drawn(&CALM, (0., 100.), false);
    assert_eq!(changed(&even, &drawn(&CALM, (0., 100.), true)), None);
    // A value at 0 is past the lower end, and leaves the scale.
    let mut zero = CALM;
    zero[8] = 0.;
    let [left, ..] = changed(&log, &drawn(&zero, (1., 100.), true)).unwrap();
    assert!(left as f32 > 420. / 2. * LINE as f32, "{left}");
}

#[test]
fn the_legend_of_a_chart_keeps_its_values_in_a_narrow_pane() {
    let long = CALM.map(|v| v * 1000.).to_vec();
    for wide in (240..=640).step_by(20) {
        for how in [(false, false), (true, false)] {
            let wide = wide as f32;
            let scale = ((1., 100_000.), false);
            let (mut shot, top) = charted(wide, Mode::Light, &[long.clone(), long.clone()], scale, how);
            let view = shot.view.clone();
            shot.act(move |_, cx| {
                view.update(cx, |chart, cx| {
                    chart.lined = true;
                    cx.notify();
                });
            });
            shot.act(|window, _| {
                let wrong = outside(window, px(0.), px(wide), false);
                assert!(wrong.is_empty(), "{wide}: {}", wrong.join("\n"));
            });
            let mut above = vec![];
            shot.act(|window, _| {
                let scale = window.scale_factor();
                for text in window.painted_underlines() {
                    let b = text.bounds;
                    if b.top().as_f32() / scale < top - 4. {
                        above.push((b.left().as_f32() / scale, b.size.width.as_f32() / scale));
                    }
                }
            });
            // Two names with their values, and the day.
            assert_eq!(above.len(), if how.0 { 5 } else { 4 }, "{above:?} at {wide}");
            for item in above[..4].chunks(2) {
                let [(name, long), (value, short)] = item else {
                    unreachable!()
                };
                assert!(*long > 100., "{above:?} at {wide}");
                // "20,000" or "60,000" whole, after the name.
                assert!(
                    *short > 30. && *short < 60. && *value >= name + long,
                    "{above:?} at {wide}"
                );
            }
        }
    }
}

// The left and right of each text, line by line from the top.
fn lines<V: Render>(shot: &mut Shot<V>) -> Vec<Vec<(f32, f32)>> {
    let mut lines: Vec<(f32, Vec<(f32, f32)>)> = vec![];
    shot.act(|window, _| {
        let scale = window.scale_factor();
        for text in window.painted_underlines() {
            let (left, wide) = (text.bounds.left().as_f32(), text.bounds.size.width.as_f32());
            let (top, sides) = (
                text.bounds.top().as_f32() / scale,
                (left / scale, (left + wide) / scale),
            );
            match lines.iter_mut().find(|(at, _)| (*at - top).abs() < 1.) {
                Some((_, texts)) => texts.push(sides),
                None => lines.push((top, vec![sides])),
            }
        }
    });
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines.into_iter().map(|(_, texts)| texts).collect()
}

#[test]
fn long_headings_and_numbers_stand_in_their_columns() {
    // The last three are as wide as their widest number: "1,234,567,890.00", the line under 3, and the 90 they ask for.
    const WIDTHS: [f32; 3] = [117., 183., 90.];
    // The icon and its gap.
    const ARROW: f32 = 14.;
    let gap = f32::from(tokens::SPACE_16);
    let start = f32::from(kit::ROW_PAD + tokens::LINE);
    let sorts = ["name", "price", "change", "none"].map(|by| [Sort::up(by), Sort::down(by)]);
    for wide in [240., 420., 800.] {
        for sort in sorts.into_iter().flatten() {
            let room = size(px(wide), px(300.));
            let mut shot = Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, move |_, _| LongTable(sort));
            let rest = WIDTHS.iter().sum::<f32>() + gap * 3. + start * 2.;
            let first = (wide - rest).max(96.);
            let mut columns = vec![(start, start + first)];
            for wide in WIDTHS {
                let from = columns.last().unwrap().1 + gap;
                columns.push((from, from + wide));
            }
            let mut seen = [0; 4];
            // What stands out of view is not drawn, so look at both ends.
            for scrolled in [0., (first + rest - wide).max(0.)] {
                for (row, texts) in lines(&mut shot).into_iter().enumerate() {
                    for (left, right) in texts {
                        let at = |(from, to): &(f32, f32)| left > from - scrolled - 1. && right < to - scrolled + 1.;
                        let column = columns.iter().position(at);
                        let text = format!("{left}..{right} in line {row} at {wide}, {sort:?}, scrolled {scrolled}");
                        let column = column.unwrap_or_else(|| panic!("{text}: over the edge of {columns:?}"));
                        seen[column] += 1;
                        let sorts = ["name", "price", "change", ""][column] == sort.by;
                        if row == 0 && sorts {
                            let (from, to) = columns[column];
                            let room = (left - from + scrolled) + (to - scrolled - right);
                            assert!(room > ARROW - 1., "{text}: no room for the arrow");
                        }
                    }
                }
                shot.act(|window, cx| {
                    let wheel = ScrollEvent {
                        position: point(px(100.), px(60.)),
                        delta: ScrollDelta::Pixels(point(px(-2000.), px(0.))),
                        ..Default::default()
                    };
                    window.dispatch_event(wheel.to_platform_input(), cx);
                });
            }
            assert!(seen.iter().all(|n| *n >= 3), "{wide}, {sort:?}: {seen:?}");
        }
    }
}

#[test]
fn the_names_of_a_table_can_be_read_in_the_smallest_window() {
    let page = Page::all().into_iter().find(|page| page.slug == "tables").unwrap();
    let (mut shot, _) = alone(&page.samples[0]);
    let mut names = vec![];
    shot.act(|window, _| {
        let scale = window.scale_factor();
        let first = f32::from(BESIDE + kit::ROW_PAD + tokens::LINE);
        for text in window.painted_underlines() {
            let (left, wide) = (
                text.bounds.left().as_f32() / scale,
                text.bounds.size.width.as_f32() / scale,
            );
            if (left - first).abs() < 1. {
                names.push(wide);
            }
        }
    });
    // The heading, two long names and "Old Mill".
    assert_eq!(names.len(), 4, "{names:?}");
    assert_eq!(names.iter().filter(|wide| **wide > 80.).count(), 2, "{names:?}");
    assert!(names.iter().all(|wide| *wide > 45.), "{names:?}");
}

#[test]
fn every_page_stands_in_the_smallest_window() {
    let room = size(SMALLEST.width, px(7000.));
    let mut shot = Shot::open_with(Arc::new(Letters::new()), room, Mode::Light, |window, cx| {
        Lined(cx.new(|cx| Gallery::new(window, cx)))
    });
    let gallery = shot.cx.read_entity(&shot.view, |lined, _| lined.0.clone());
    let mut wrong = vec![];
    for (at, page) in Page::all().iter().enumerate() {
        for (tab, name) in page.tabs.iter().map(|t| &t.name).enumerate() {
            let shown = gallery.clone();
            shot.act(move |_, cx| {
                shown.update(cx, |gallery, cx| {
                    (gallery.at, gallery.tab) = (at, tab);
                    cx.notify();
                });
            });
            let scrolls = page.slug == WITH_CODE || SCROLLS.iter().any(|(slug, _)| *slug == page.slug);
            shot.act(|window, _| {
                // The list of pages is the first column.
                for part in outside(window, px(0.), SMALLEST.width - PAGE_PAD, scrolls) {
                    wrong.push(format!("{} {name}: {part}", page.slug));
                }
            });
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Letters as wide as those of the fonts, without a picture. The text system of tests has one width for all of them.
struct Letters(Vec<FontRef<'static>>);

// After those of Inter.
const CODE: FontId = FontId(3);

impl Letters {
    fn new() -> Self {
        let files: [&'static [u8]; 3] = [
            include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
            include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
            include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
        ];
        Self(files.map(|file| FontRef::new(file).unwrap()).into())
    }

    // In parts of the size of the text.
    fn width(&self, font: FontId, glyph: GlyphId) -> f32 {
        let known = self.0.get(font.0).and_then(|face| {
            face.glyph_metrics(FontSize::new(1.), LocationRef::default())
                .advance_width(skrifa::GlyphId::new(glyph.0))
        });
        known.unwrap_or(0.6)
    }
}

impl PlatformTextSystem for Letters {
    fn add_fonts(&self, _: Vec<Cow<'static, [u8]>>) -> Result<()> {
        Ok(())
    }

    fn all_font_names(&self) -> Vec<String> {
        vec![]
    }

    fn font_id(&self, font: &Font) -> Result<FontId> {
        Ok(match font.weight.0 {
            _ if font.family == tokens::FONT_CODE => CODE,
            ..450. => FontId(0),
            ..550. => FontId(1),
            _ => FontId(2),
        })
    }

    fn font_metrics(&self, font: FontId) -> FontMetrics {
        NoopTextSystem::new().font_metrics(font)
    }

    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        NoopTextSystem::new().typographic_bounds(font, glyph)
    }

    fn advance(&self, font: FontId, glyph: GlyphId) -> Result<Size<f32>> {
        Ok(size(self.width(font, glyph) * 1000., 0.))
    }

    fn glyph_for_char(&self, font: FontId, letter: char) -> Option<GlyphId> {
        let face = self.0.get(font.0);
        let glyph = face.map_or(Some(0), |face| face.charmap().map(letter).map(|g| g.to_u32()));
        Some(GlyphId(glyph.unwrap_or(0)))
    }

    fn glyph_raster_bounds(&self, glyph: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        NoopTextSystem::new().glyph_raster_bounds(glyph)
    }

    fn rasterize_glyph(
        &self,
        glyph: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        NoopTextSystem::new().rasterize_glyph(glyph, bounds)
    }

    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        NoopTextSystem::new().recommended_rendering_mode(font, size)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        let mut line = NoopTextSystem::new().layout_line(text, font_size, runs);
        line.width = px(0.);
        line.runs.clear();
        let mut from = 0;
        for run in runs {
            let mut glyphs = ShapedGlyphs::default();
            for (i, letter) in text[from..from + run.len].char_indices() {
                let id = self.glyph_for_char(run.font_id, letter).unwrap();
                glyphs.push(ShapedGlyph {
                    id,
                    position: point(line.width, px(0.)),
                    index: from + i,
                    is_emoji: false,
                });
                line.width += font_size * self.width(run.font_id, id);
            }
            from += run.len;
            line.runs.push(ShapedRun {
                font_id: run.font_id,
                glyphs,
            });
        }
        line
    }
}
