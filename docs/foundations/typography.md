---
title: Typography
group: Foundations
summary: Six sizes, three weights and a muted colour show what matters most.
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

One large title, a semibold label over each group, and a muted line under each name. `kit::title_bar`, `kit::section` and
`kit::lines` set this for you.

## Sizes

![Six sizes from 28 to 12 px, each with its name and use](images/typography-sizes-light.png)

Most of a page is 14 px. To make something stand out, try space first, then the strong colour, then weight.

## Weights

![Normal, medium and semibold, each with its use](images/typography-weights-light.png)

## Fonts

![A line of Inter and a line of code in the font of the system](images/typography-fonts-light.png)

The interface is in Inter, which comes with the library. Code is in the system's font.

## Reading

- A page is at most 780 px wide.
- Numbers are right-aligned, with the same number of decimals.
- `kit::cut` shortens a long name and shows it whole in a tooltip. A sentence wraps.

## Do and don't

- Do use `TEXT_LARGE_TITLE` once on a page.
- Don't set text in capitals.
