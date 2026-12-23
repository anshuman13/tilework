---
title: Stat
group: Marks and content
summary: Shows a number that a page is about, with its name and how it changed.
names: [stat]
related: [charts, description-list, badge]
since: 0.2.0
---

## When to use

- For the two to four numbers people open a page for.

## When not to use

- For a number with a history, use a chart.
- For many facts, use a description list.

## Example

![Nights this year is 42, Spent is 61,200 with a red line that it is over budget, and Cities is 9](images/stat-example-light.png)

<!-- code: example -->
```rust
let more = Some(("6 more than last year".into(), Tone::Neutral));
let over = Some(("1,200 over budget".into(), Tone::Err));
div()
    .flex()
    .flex_wrap()
    .gap(tokens::SPACE_24)
    .child(stat("Nights this year", "42", more, &c).flex_1())
    .child(stat("Spent", "61,200", over, &c).flex_1())
    .child(stat("Cities", "9", None, &c).flex_1())
```
<!-- end -->

## Do and don't

- Do say what it is compared with.
- Do give a tone only when the change is good or bad.

## Accessibility

- The change says in words what its colour means.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `stat(label, value, change, c)` | A number that a page is about: what it counts, the number, and how it changed when that is known. |
<!-- end -->
