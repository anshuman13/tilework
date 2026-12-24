---
title: Card
group: Layout
summary: Holds rows or other content in one frame.
names: [kit::card, kit::list, kit::round_ends]
also: [panel, group box, tile, surface]
related: [section, list-row, long-list]
since: 0.1.0
---

## Example

![A card called Weather in Oslo with one sentence](images/card-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
kit::card(&c)
    .p(tokens::SPACE_16)
    .gap(tokens::SPACE_8)
    .child(div().text_color(c.fg_strong).child("Weather in Oslo"))
    .child("Snow in the morning, clear after noon.")
```
<!-- end -->

</details>

## Variants

The second value of `kit::list` says where the lines between rows start.

![Friday, Saturday and Sunday in one card with lines between them](images/card-list-light.png)

<details>
<summary>Code</summary>

<!-- code: list -->
```rust
let days = ["Friday", "Saturday", "Sunday"]
    .map(|day| kit::row(day, &c).child(kit::lines(day, None, &c)).into_any_element());
kit::list(days.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## When to use

- `kit::list`, for rows
- `kit::card`, for anything else that belongs together

## When not to use

- No card, for running text or a form
- A long list, for hundreds of rows

## Do and don't

- Don't put a card in a card.
- Don't put a card around each row.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::card(c)` | A bordered box for rows or other content. |
| `kit::list(rows, inset, c)` | A card of rows with hairline separators starting at `inset`. A row that fills only a part of itself rounds that part with `round_ends`. A screen reader finds a list and is given its number of rows, unless a row has a role other than `ListItem`; what you add with `.child` stands after the list. |
| `kit::round_ends(el, first, last)` | Rounds a card's first and last row to the inside of its border: a card clips to a rectangle, so a filled row would show square corners. |
<!-- end -->

</details>
