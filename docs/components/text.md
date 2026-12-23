---
title: Text
group: Marks and content
summary: Uses five sizes and two greys to show what matters.
names: [kit::cut]
related: [list-row, section, page]
since: 0.1.0
---

## When to use

- `tokens::TEXT_BODY` for rows, fields and running text.
- `TEXT_SMALL` for what stands under a title, and `TEXT_META` for times and marks.
- `TEXT_TITLE` for the title of a dialog or part, and `TEXT_LARGE_TITLE` for the title of the page, once.
- `kit::cut` for one line that may be too long.

## Example

![A title, a sentence, a small muted line, and a line that ends in three dots](images/text-example-light.png)

<!-- code: example -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_4)
    .child(
        div()
            .text_size(tokens::TEXT_TITLE)
            .text_color(c.fg_strong)
            .child("The way there"),
    )
    .child("The night train leaves at 23:03 and is in Oslo for breakfast.")
    .child(
        div()
            .text_size(tokens::TEXT_SMALL)
            .text_color(c.fg_muted)
            .child("Changed on 22 Dec"),
    )
    .child(
        div()
            .w(px(260.))
            .child(kit::cut("One line that is cut where its room ends")),
    )
```
<!-- end -->

## Variants

![The five sizes in a list, from 28 to 12 px](images/text-sizes-light.png)

## Do and don't

- Do show what matters with weight and space before you add another size.
- Do use `fg_strong` for titles, `fg` for text and `fg_muted` for what can be skipped.
- Do write titles and buttons like a sentence, with one capital.
- Don't cut a text that people need. Let it wrap.

## Accessibility

- `kit::cut` shows the whole text in a tooltip when it is cut.
- `contrast::check` tells which of your own colours are hard to read.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::cut(text)` | One line of text with an ellipsis where it is too long, and then the full text in a tooltip. |
<!-- end -->
