---
title: Stat
group: Content
summary: Shows one important number, with its name and how it changed.
names: [stat]
also: [metric, kpi, number]
related: [charts, description-list, badge]
since: 0.2.0
---

## Example

![Nights this year is 42, 6 more than last year](images/stat-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let more = Some(("6 more than last year".into(), Tone::Neutral));
stat("Nights this year", "42", more, &c)
```
<!-- end -->

</details>

## Variants

### In a row

Side by side they share the width with `flex_1`. The tone says whether the change is good or bad.

![Oslo is 8,200 and over budget in red, Bergen is 4,700 and under budget in green](images/stat-row-light.png)

<details>
<summary>Code</summary>

<!-- code: row -->
```rust
let over = Some(("1,200 over budget".into(), Tone::Err));
let under = Some(("300 under budget".into(), Tone::Ok));
div()
    .flex()
    .gap(tokens::SPACE_24)
    .child(stat("Oslo", "8,200", over, &c).flex_1())
    .child(stat("Bergen", "4,700", under, &c).flex_1())
```
<!-- end -->

</details>

## When to use

- For the one to four numbers people open a page for

## When not to use

- For a number with a history, use a [chart](charts.md).
- For many facts, use a [description list](description-list.md).

## Do and don't

- Do say what it is compared with.
- Do write the unit when the name does not say it.
- Don't give a tone to a change that is neither good nor bad.

## Accessibility

Say in words what the colour means, such as "over budget".

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `stat(label, value, change, c)` | A number that a page is about: what it counts, the number, and how it changed when that is known. The number stays on one line, in smaller letters where it has no room. |
<!-- end -->

</details>
