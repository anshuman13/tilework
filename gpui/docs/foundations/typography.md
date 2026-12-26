---
title: Typography
group: Foundations
summary: Size, weight and a muted colour show what matters most.
also: [font, type scale, text size, heading]
related: [text, section, writing, layout]
since: 0.2.0
---

## Example

![The page title Bergen, 3 nights in May under it, the label Bookings, and two rows with a price at the right](images/typography-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let rows = [("Hotel", "1,240 kr"), ("Train", "890 kr")].map(|(name, price)| {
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

</details>

## Most used

![Four sizes: 28 px for a page, 16 for a dialog, 14 for text and 13 for descriptions](images/typography-used-light.png)

## Do and don't

- Do try space first to make something stand out, then the strong colour, then weight.
- Do align numbers right, with the same number of decimals.
- Do give numbers under each other `tokens::even_digits`, as a table does.
- Don't set text in capitals.

## All text styles

### Sizes

![Ten sizes from 28 to 12 px, each with its name and use](images/typography-sizes-light.png)

`LINE_SMALL`, `LINE_BODY`, `LINE_READING` and `LINE_TITLE` are the heights of their lines.

### Weights

![Normal, medium and semibold, each with its use](images/typography-weights-light.png)

### Fonts

Inter comes with the library. The code font is the one of the system.

![A line of Inter and a line of code in the font of the system](images/typography-fonts-light.png)
