---
title: Dashboards
group: Patterns
summary: A page of numbers and charts that answers one question at a glance.
related: [stat, charts, table, segmented-control]
since: 0.2.0
---

## When to use

- When people come back often to see whether all is well.

## When not to use

- To look into one thing, use a table.
- For a number needed once, use a sentence.

## How it works

![Three numbers at the top, one of them 1,378 over budget in red, then a line that passes the budget, then what is still to pay](images/dashboards-example-light.png)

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
```
<!-- end -->

1. **The answer.** Two to four numbers with `stat`, each compared with something.
2. **How it came about.** One or two charts of the same numbers.
3. **What to do.** A short list of what needs someone.

Leave out every number that does not help to answer the question.

### Which picture

| What it shows | Component |
| --- | --- |
| One number and whether it is good | `stat` |
| Change over time | `chart::chart` with one to four lines |
| Change against the start | the same with `percent` |
| A share of a limit | `Progress`, or a chart `within` 0 and the limit |
| Many things by the same values | `table`, with `chart::spark` for the direction |
| Parts of a whole | a table with the share as a number |

### One period

One choice at the top, with `Choices::segments`, works on everything below. Name the period over each chart.

### Fresh data

Show when it was read: "Updated 08:40". Keep the old numbers while new ones come, and let a part that fails say so with
`kit::failed`.

## Do and don't

- Do give a series the same colour in every chart.
- Do round: "15,378", not "15,378.02".
- Don't use two scales in one chart.

## Accessibility

- A chart is not read out yet. Give its numbers in text or a table too.
- Name the lines in the legend.
