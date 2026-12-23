---
title: Card
group: Layout
summary: Holds rows or other content in one frame.
names: [kit::card, kit::list, kit::round_ends]
related: [section, list-row, long-list]
since: 0.1.0
---

## When to use

- `kit::list` for rows, with lines between them.
- `kit::card` for anything else that belongs together.

## When not to use

- For running text or a form.
- For hundreds of rows, use a long list.

## Example

![A card called Weather in Oslo with one sentence](images/card-example-light.png)

<!-- code: example -->
```rust
kit::card(&c)
    .p(tokens::SPACE_16)
    .gap(tokens::SPACE_8)
    .child(div().text_color(c.fg_strong).child("Weather in Oslo"))
    .child("Snow in the morning, clear and −4° after noon.")
```
<!-- end -->

## Variants

![Friday, Saturday and Sunday in one card with lines between them](images/card-list-light.png)

<!-- code: list -->
```rust
let days = ["Friday", "Saturday", "Sunday"]
    .map(|day| kit::row(day, &c).child(kit::lines(day, None, &c)).into_any_element());
kit::list(days.into(), kit::ROW_PAD, &c)
```
<!-- end -->

The second value of `kit::list` says where the lines start: `kit::ROW_PAD` at the text, `kit::LEAD_INSET` after an icon,
`kit::TILE_INSET` after a tile.

## Do and don't

- Don't put a card in a card, or a card around each row.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::card(c)` | A bordered box for rows or other content. |
| `kit::list(rows, inset, c)` | A card of rows with hairline separators starting at `inset`. A row that fills only a part of itself rounds that part with `round_ends`. |
| `kit::round_ends(el, first, last)` | Rounds a card's first and last row to the inside of its border: a card clips to a rectangle, so a filled row would show square corners. |
<!-- end -->
