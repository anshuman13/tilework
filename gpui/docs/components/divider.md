---
title: Divider
group: Content
summary: Draws a line between two things.
names: [Divider]
also: [separator, horizontal rule, line]
related: [section, card]
since: 0.1.0
---

## Example

![A line between Four days in Oslo and Two days in Bergen](images/divider-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child("Four days in Oslo")
    .child(Divider::new())
    .child("Two days in Bergen")
```
<!-- end -->

</details>

## Variants

### Upright

Between two things on one line, use `upright`.

![An upright line between Train and Hotel](images/divider-upright-light.png)

<details>
<summary>Code</summary>

<!-- code: upright -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_12)
    .child("Train")
    .child(Divider::new().upright())
    .child("Hotel")
```
<!-- end -->

</details>

### With a word

Between two ways to do the same, put a word such as "or" in the line with `label`.

![A line with the word or in the middle](images/divider-label-light.png)

<details>
<summary>Code</summary>

<!-- code: label -->
```rust
Divider::new()
    .label("or")
```
<!-- end -->

</details>

## When to use

- Between parts that would run together without it

## When not to use

- Between parts of a page, use a [section](section.md) with a label.
- Between rows, use the list of a [card](card.md). It draws the lines itself.

## Do and don't

- Do try more space first.
- Don't draw a line under every title.

## Accessibility

A screen reader says its text and leaves out the line.

## API

<details>
<summary>API</summary>

<!-- api -->
### Divider

A line between things: across, with a text in it when it has one, or `upright` in a row.

| Name | What it does |
| --- | --- |
| `Divider::new()` | A line across. |
| `.label(text)` | A short text in the middle of the line. |
| `.upright()` | A line from top to bottom, for a flex row. |
<!-- end -->

</details>
