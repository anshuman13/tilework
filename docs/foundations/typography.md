---
title: Typography
group: Foundations
summary: Shows order with six sizes, three weights and a muted colour.
related: [text, section, writing, layout]
since: 0.2.0
---

## How it is used

![The page title Bergen, 3 nights in May under it, the label Bookings, and two rows with a price at the right](images/typography-example-light.png)

<!-- code: example -->
```rust
let rows = [("Hotel", "1 240 kr"), ("Train", "890 kr")].map(|(name, price)| {
    kit::still_row(name)
        .child(kit::lines(name, Some("Booked on 2 May".into()), &c))
        .child(kit::end(price, c.fg_muted))
        .into_any_element()
});
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_24)
    .child(kit::title_bar("Bergen", Some("3 nights in May".into()), &c))
    .child(kit::group(
        kit::section("Bookings", &c),
        kit::list(rows.into(), kit::ROW_PAD, &c),
    ))
```
<!-- end -->

The page has one large title. A label in semibold stands over each group. In a row, the name is in the strong colour and the line
under it in the muted one. `kit::title_bar`, `kit::section` and `kit::lines` set this for you.

## Sizes

![Six sizes from 28 to 12 px, each with its name and use](images/typography-sizes-light.png)


Most of a page is 14 px. To make something stand out, first give it more space, then the strong colour, then more weight. Take
another size only when that is not enough.

## Weights

![Normal, medium and semibold, each with its use](images/typography-weights-light.png)


## Fonts

![A line of Inter and a line of code in the font of the system](images/typography-fonts-light.png)


The interface is in Inter, which comes with the library. Turn off the feature `fonts` to load it yourself. Code is in the font that the
system uses for it.

## Reading

- A page is at most 780 px wide, so that a line of text stays easy to follow.
- Numbers that are compared stand at the right, under each other, with the same number of decimals.
- `kit::cut` ends a name that is too long with three dots and shows all of it in a tooltip. A sentence wraps.

## Do and don't

- Do use `TEXT_LARGE_TITLE` once on a page.
- Do write a heading for a group that has more than a few rows.
- Don't set text in capitals. It is slower to read, and some screen readers spell it out.
- Don't use weight inside a sentence to stress a word.
