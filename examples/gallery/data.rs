use gpui_kit::prelude::*;
use gpui_kit::*;
use jiff::ToSpan;
use jiff::civil::date;
use tilework_gpui::chart::{Chart, Series};
use tilework_gpui::table::{Column, Row, Sort};
use tilework_gpui::*;

use super::{Cx, case, press, spot, stack};
use crate::Gallery;

pub const CHARTS: usize = 8;

// The day `n` days after 22 December 2025, as YYYY-MM-DD.
fn day(n: i64) -> String {
    date(2025, 12, 22).saturating_add(n.days()).to_string()
}

// Made-up values over a year, every third day: a wave around a straight line from `from` to `to`.
fn wave(from: f64, to: f64, swing: f64) -> Vec<(String, f64)> {
    (0..=121i32)
        .map(|i| {
            let at = f64::from(i) / 121.0;
            let bend = (at * 19.0).sin() + (at * 47.0).sin() / 2.0;
            // The wave starts and ends on the line.
            let v = from + (to - from) * at + swing * bend * (at * std::f64::consts::PI).sin();
            (day(i64::from(i) * 3), v)
        })
        .collect()
}

// A chart of one series under its number.
fn single(g: &Gallery, i: usize, line: Series, more: fn(Chart) -> Chart, cx: &App) -> Div {
    let c = Theme::of(cx).c;
    let head = line.read(g.charts[i].read(cx).day()).map(|r| {
        let tone = if r.change < 0. { c.loss } else { c.gain };
        chart::head(
            chart::number_text(r.value),
            r.pct.map(|p| (chart::percent_text(p), tone)),
            r.day.map_or_else(|| "past year".to_string(), chart::day_text),
            &c,
        )
    });
    let chart = chart::chart(id(i), &g.charts[i], vec![line], chart::number_text);
    stack().children(head).child(more(chart))
}

fn id(i: usize) -> SharedString {
    format!("chart-{i}").into()
}

pub fn charts(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let plain = |chart: Chart| chart;
    let rising = wave(140.0, 182.0, 9.0);
    let falling = wave(182.0, 141.0, 9.0);
    let mut holed = wave(140.0, 171.0, 9.0);
    holed.drain(50..68);
    let one = vec![(day(0), 140.0)];
    let index = Series::new("Index", c.chart2, wave(0.0, 9.0, 3.0));
    let fund = Series::new("Fund", c.chart1, wave(0.0, 14.0, 4.0));
    let around = Series::new("", c.chart1, wave(0.0, -2.0, 6.0));
    let traded = Series::new("", c.fg_muted, rising.clone());
    let sparks = [Some(true), Some(false), None].map(|up| {
        let from = if up == Some(false) { &falling } else { &rising };
        chart::spark(&from.iter().map(|p| p.1).collect::<Vec<_>>(), up, &c)
    });
    let marks = |chart: Chart| chart.marks([(day(60), true), (day(190), true), (day(280), false)]);
    let percent = |i: usize, lines| chart::chart(id(i), &g.charts[i], lines, chart::percent_text).percent();
    stack()
        .gap(tokens::SPACE_24)
        .child(case(
            "Rising",
            single(g, 0, Series::new("", c.gain, rising), plain, cx),
            cx,
        ))
        .child(case(
            "Falling",
            single(g, 1, Series::new("", c.loss, falling), plain, cx),
            cx,
        ))
        .child(case("Two series", spot("two", percent(2, vec![fund, index])), cx))
        .child(case(
            "With a gap",
            single(g, 3, Series::new("", c.chart1, holed), plain, cx),
            cx,
        ))
        .child(case(
            "One point",
            single(g, 4, Series::new("", c.chart1, one), plain, cx),
            cx,
        ))
        .child(case(
            "No values",
            single(g, 5, Series::new("", c.chart1, vec![]), plain, cx),
            cx,
        ))
        .child(case("Percent around 0", percent(6, vec![around]), cx))
        .child(case("With trades", single(g, 7, traded, marks, cx), cx))
        .child(case(
            "In a row",
            div().flex().gap(tokens::SPACE_24).children(sparks),
            cx,
        ))
        .into_any_element()
}

const COLUMNS: &[Column] = &[
    Column::first("Trip", "name"),
    Column::new("Nights", "nights", px(80.)).wide_only(),
    Column::new("Price", "price", px(110.)),
    Column::new("Past year", "", px(90.)),
];

const TRIPS: [(&str, f64, Option<f64>, f64); 5] = [
    ("Oslo", 3., Some(4200.), 1.4),
    ("Bergen", 5., Some(7950.5), -2.1),
    ("Trondheim", 2., Some(3100.), 0.6),
    (
        "A trip with a name that is too long for the first column of the table",
        14.,
        Some(21_400.),
        3.,
    ),
    ("Not booked yet", 4., None, 0.),
];

pub fn table(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let mut trips = TRIPS;
    let sort = g.sort;
    trips.sort_by(|a, b| match sort.by {
        "name" => sort.words(a.0, b.0),
        "nights" => sort.numbers(Some(a.1), Some(b.1)),
        _ => sort.numbers(a.2, b.2),
    });
    let draw = move |i: usize, _: &mut Window, _: &mut App| {
        let (name, nights, price, change) = trips[i];
        let under = price.map(|_| chart::percent_text(change));
        let price = price.map_or_else(|| "-".to_owned(), chart::number_text);
        let closes: Vec<_> = wave(100., 100. + change * 4., 3.).iter().map(|p| p.1).collect();
        Row {
            frame: kit::row(("trip", i), &c),
            cells: vec![
                kit::cut(name).into_any_element(),
                table::number(chart::number_text(nights), c.fg, None, &c),
                table::number(price, c.fg_strong, under, &c),
                chart::spark(&closes, (change != 0.).then_some(change > 0.), &c),
            ],
        }
    };
    let me = cx.entity().downgrade();
    let pick = move |sort: Sort, _: &mut Window, cx: &mut App| {
        let _ = me.update(cx, |g, cx| {
            g.sort = sort;
            cx.notify();
        });
    };
    let foot = kit::show_all("trips-all", 40, &c).on_click(press("Show all 40", cx));
    let wide = table::table("trips", COLUMNS, sort, pick.clone(), trips.len(), draw).foot(Some(foot));
    let narrow = table::table("trips-narrow", COLUMNS, sort, pick, trips.len(), draw);
    stack()
        .gap(tokens::SPACE_24)
        .child(wide)
        .child(case("In a narrow page", div().w(px(460.)).child(narrow), cx))
        .into_any_element()
}
