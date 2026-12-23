use gpui_kit::*;
use jiff::ToSpan;
use jiff::civil::date;
use tilework_gpui::chart::{self, Series};
use tilework_gpui::prelude::*;
use tilework_gpui::stat;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| cx.new(Costs::new).into())];

// What was spent by each day of twelve weeks, made up.
fn spent() -> Vec<(String, f64)> {
    let mut sum = 0.;
    (0..84i32)
        .map(|i| {
            let day = date(2026, 3, 2).saturating_add(i.days());
            sum += 180. + 140. * (f64::from(i) * 0.7).sin();
            (day.to_string(), sum)
        })
        .collect()
}

// docs: example
struct Costs {
    // Pairs such as ("2026-05-17", 12400.).
    days: Vec<(String, f64)>,
    pointed: Entity<chart::Cursor>,
}

impl Costs {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            days: spent(),
            pointed: chart::cursor(cx),
        }
    }
}

impl Render for Costs {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        // First the answer: a few numbers, each with what it is measured against.
        let over = Some(("1,378 over budget".into(), Tone::Err));
        let less = Some(("2 fewer than last spring".into(), Tone::Neutral));
        let numbers = div()
            .flex()
            .flex_wrap()
            .gap(tokens::SPACE_24)
            .child(stat("Spent", "15,378", over, &c).flex_1())
            .child(stat("Trips", "4", less, &c).flex_1())
            .child(stat("Left to pay", "2,650", None, &c).flex_1());
        // Then how it came about.
        let line = Series::new("Spent", c.chart1, self.days.clone());
        let budget = Series::new(
            "Budget",
            c.chart2,
            self.days
                .iter()
                .map(|(day, _)| (day.clone(), 14_000.))
                .collect::<Vec<_>>(),
        );
        let chart = chart::chart("spent", &self.pointed, vec![line, budget], |v| {
            chart::number_text(v.round())
        });
        // Last what to do about it.
        let due = kit::row("mill", &c)
            .aria_label("Old Mill, to pay before Friday")
            .child(kit::lines("Old Mill", Some("Pay before Friday".into()), &c))
            .child(kit::end("2,650", c.fg));
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_24)
            .child(numbers)
            .child(kit::group(kit::section("Spent since March", &c), chart))
            .child(kit::group(
                kit::section("To pay", &c),
                kit::list(vec![due.into_any_element()], kit::ROW_PAD, &c),
            ))
    }
}
// docs: end
