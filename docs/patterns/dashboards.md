---
title: Dashboards
group: Patterns
summary: A page of numbers and charts that answers one question.
also: [metrics, overview page, kpi]
related: [stat, charts, table, segmented-control]
since: 0.2.0
---

## How it works

![Two numbers, one of them 1,378 over budget in red, and a line that passes the budget](images/dashboards-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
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
            .gap(tokens::SPACE_24)
            .child(stat("Spent", "15,378", over, &c).flex_1())
            .child(stat("Trips", "4", less, &c).flex_1());
        // Then how it came about.
        let line = Series::new("Spent", c.chart1, self.days.clone());
        let budget = Series::new(
            "Budget",
            c.chart6,
            self.days
                .iter()
                .map(|(day, _)| (day.clone(), 14_000.))
                .collect::<Vec<_>>(),
        )
        .stroke(chart::Stroke::Dashed);
        let chart = chart::chart("spent", &self.pointed, vec![line, budget], |v| {
            chart::number_text(v.round())
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_24)
            .child(numbers)
            .child(kit::group(kit::section("Spent since March", &c), chart))
    }
}
```
<!-- end -->

</details>

- **Start with the answer:** two to four numbers, each compared with something.
- **Show how it got there** in one or two charts.
- **Leave out numbers** that don't help answer the question.

## When to use

- When people come back often to see whether all is well

## When not to use

- A table, to look into one thing
- A sentence, for a number needed once

## Do and don't

- Do let one choice of period work on the whole page.
- Do keep the old numbers while new ones come, and say when they were read.
- Do give a series the same colour in every chart.
- Don't use two scales in one chart.

## Accessibility

- A screen reader says the first and last values of a chart. Say in a sentence what it shows.
- Name the lines in the legend.
