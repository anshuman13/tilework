use gpui_kit::*;
use jiff::ToSpan;
use jiff::civil::date;
use tilework_gpui::chart::{self, Series};
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(Price::new).into()),
    Sample::view("percent", |_, cx| Other::view(Other::percent, cx)),
    Sample::still("spark", spark),
    Sample::view("pointed", |_, cx| Other::view(Other::head, cx)).after(&[Act::Hover(300., 150.)], 0.),
];

// Made-up values over a year, every third day: a wave around a straight line.
fn wave(from: f64, to: f64, swing: f64) -> Vec<(String, f64)> {
    (0..=121i32)
        .map(|i| {
            let at = f64::from(i) / 121.0;
            let bend = (at * 19.0).sin() + (at * 47.0).sin() / 2.0;
            let day = date(2025, 12, 22).saturating_add((i * 3).days());
            // The wave starts and ends on the line.
            let v = from + (to - from) * at + swing * bend * (at * std::f64::consts::PI).sin();
            (day.to_string(), v)
        })
        .collect()
}

// docs: example
struct Price {
    days: Vec<(String, f64)>,
    pointed: Entity<chart::Cursor>,
}

impl Price {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            // Pairs such as ("2026-05-17", 1240.).
            days: wave(1240., 1420., 60.),
            pointed: chart::cursor(cx),
        }
    }
}

impl Render for Price {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let line = Series::new("Price", c.chart1, self.days.clone());
        let chart = chart::chart("price", &self.pointed, vec![line], chart::number_text);
        kit::group(kit::section("Price of a night, past year", &c), chart)
    }
}
// docs: end

// A chart with a number over it, or one of two lines.
struct Other {
    pointed: Entity<chart::Cursor>,
    draw: fn(&Self, &mut Context<Self>) -> AnyElement,
}

impl Render for Other {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.draw)(self, cx)
    }
}

impl Other {
    fn view(draw: fn(&Self, &mut Context<Self>) -> AnyElement, cx: &mut App) -> AnyView {
        cx.new(|cx| Self {
            pointed: chart::cursor(cx),
            draw,
        })
        .into()
    }

    fn head(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = Theme::of(cx).c;
        let line = Series::new("Price", c.chart1, wave(1240., 1420., 60.));
        // docs: pointed
        let head = chart::head_of(&line, &self.pointed, "past year", chart::number_text, cx);
        let chart = chart::chart("price", &self.pointed, vec![line], chart::number_text);
        // docs: end
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12)
            .children(head)
            .child(chart)
            .into_any_element()
    }

    fn percent(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = Theme::of(cx).c;
        // docs: percent
        let lines = vec![
            Series::new("Train", c.chart1, wave(0., 14., 4.)),
            Series::new("Plane", c.chart2, wave(0., -6., 3.)),
        ];
        chart::chart("change", &self.pointed, lines, chart::percent_text)
            .percent()
            // docs: end
            .into_any_element()
    }
}

fn spark(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let (up, down) = (wave(100., 130., 9.), wave(130., 100., 9.));
    let values = |days: &[(String, f64)]| days.iter().map(|d| d.1).collect::<Vec<_>>();
    let (up, down) = (values(&up), values(&down));
    // docs: spark
    let rows = [("Oslo", "1,300", &up, true), ("Bergen", "1,000", &down, false)].map(|(name, price, days, up)| {
        kit::row(name, &c)
            .child(kit::lines(name, Some("A night, past year".into()), &c))
            .child(chart::spark(days, Some(up), &c))
            .child(kit::end(price, c.fg_strong))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
