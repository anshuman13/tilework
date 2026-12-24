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

- Space and a label, between sections
- A list, between rows

## Do and don't

- Do try more space first.

## Accessibility

A screen reader says its text and leaves out the line.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Divider` | A line between things: across, with a text in it when it has one, or `upright` in a row. |
| `Divider::new()` | A line across. |
| `.label(text)` | A short text in the middle of the line. |
| `.upright()` | A line from top to bottom, for a flex row. |
<!-- end -->

</details>
