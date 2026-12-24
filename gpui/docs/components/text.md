---
title: Text
group: Content
summary: Uses five sizes and two greys to show what matters.
names: [kit::cut]
also: [typography, heading, paragraph, truncate]
related: [list-row, section, page]
since: 0.1.0
---

## Example

![A title, a sentence and a small muted line](images/text-example-light.png)

<details>
<summary>Code</summary>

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
```
<!-- end -->

</details>

## Variants

### Sizes

`TEXT_BODY` is for rows and running text, `TEXT_SMALL` goes under a title, and `TEXT_META` is for times and marks. Use `TEXT_LARGE_TITLE` once, for the page.

![The five sizes in a list, from 28 to 12 px](images/text-sizes-light.png)

<details>
<summary>Code</summary>

<!-- code: sizes -->
```rust
let sizes = [
    ("TEXT_LARGE_TITLE", tokens::TEXT_LARGE_TITLE),
    ("TEXT_TITLE", tokens::TEXT_TITLE),
    ("TEXT_BODY", tokens::TEXT_BODY),
    ("TEXT_SMALL", tokens::TEXT_SMALL),
    ("TEXT_META", tokens::TEXT_META),
];
```
<!-- end -->

</details>

### Cut

When a line has to stay in its row, `kit::cut` ends it in dots and shows all of it in a tooltip.

![A line that ends in three dots](images/text-cut-light.png)

<details>
<summary>Code</summary>

<!-- code: cut -->
```rust
div()
    .w(px(260.))
    .child(kit::cut("One line that is cut where its room ends"))
```
<!-- end -->

</details>

## When to use

- For what people read, in the sizes and greys of the tokens

## When not to use

- For words that open something, use a [link](link.md).
- For the name of a group of rows, use a [section](section.md).
- For code, use a [code block](code-block.md).

## Do and don't

- Do try weight and space before another size.
- Do use `fg_strong` for titles, `fg` for text and `fg_muted` for the rest.
- Don't cut what people need.

## Accessibility

`contrast::check` tells which of your own colours are hard to read.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::cut(text)` | One line of text with an ellipsis where it is too long, and then the full text in a tooltip. |
<!-- end -->

</details>
