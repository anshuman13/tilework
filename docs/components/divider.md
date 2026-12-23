---
title: Divider
group: Marks and content
summary: Draws a line between two things.
names: [Divider]
related: [section, card]
since: 0.1.0
---

## When to use

- Between parts that would run together without it.
- With a text, between two ways to do the same, such as "or".

## When not to use

- Between sections of a page, use space and a section label.
- Between rows, use a list. It draws its own lines.

## Example

![Lines between texts: one across, one upright between Train and Hotel, and one with the word or](images/divider-example-light.png)

<!-- code: example -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child("Four days in Oslo")
    .child(Divider::new())
    .child(
        div()
            .flex()
            .gap(tokens::SPACE_12)
            .child("Train")
            .child(Divider::new().upright())
            .child("Hotel"),
    )
    .child(Divider::new().label("or"))
    .child("Two days in Bergen")
```
<!-- end -->

## Do and don't

- Do try more space first.
- Don't put a line under every title.

## Accessibility

- A screen reader does not mention it.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Divider` | A line between things: across, with a text in it when it has one, or `upright` in a row. |
| `Divider::new()` | A line across. |
| `.label(text)` | A short text in the middle of the line. |
| `.upright()` | A line from top to bottom, for a flex row. |
<!-- end -->
