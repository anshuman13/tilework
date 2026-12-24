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

![A card with Spent in Oslo, 4,200, 800 left of 5,000 in green, and the button See the bills](images/card-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let left = Some(("800 left of 5,000".into(), Tone::Ok));
kit::card(&c)
    .items_start()
    .p(tokens::SPACE_16)
    .gap(tokens::SPACE_12)
    .child(stat("Spent in Oslo", "4,200", left, &c))
    .child(Button::new("bills", "See the bills"))
```
<!-- end -->

</details>

## Variants

### With rows

For rows, `kit::list` draws the lines between them. Its second value says where the lines start.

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

- For running text or a form, leave the card out.
- For hundreds of rows, use a [long list](long-list.md).
- For a message, use a [banner](banner.md).

## Do and don't

- Do name what is in it, with a title or with a [section](section.md) over it.
- Don't put a card in a card.
- Don't put a card around each row.

## Accessibility

The frame is not read out, so a title has to say what belongs together.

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
