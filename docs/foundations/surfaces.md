---
title: Surfaces and corners
group: Foundations
summary: Colour and lines separate the layers. Only what opens over the page has a shadow.
also: [elevation, shadow, radius, border]
related: [colour, card, dialog, layout]
since: 0.2.0
---

## Example

![A grey side list, a page with a card in a thin line, and a box with a shadow over both](images/surfaces-layers-light.png)

<details>
<summary>Code</summary>

<!-- code: layers -->
```rust
let over = div()
    .absolute()
    .right(tokens::SPACE_12)
    .bottom(tokens::SPACE_12)
    .p(tokens::SPACE_16)
    .rounded(tokens::R_DIALOG)
    .border_1()
    .border_color(c.border)
    .bg(c.surf_overlay)
    .shadow_lg()
    .child("3. Over the page, with a shadow");
let card = kit::card(&c)
    .p(tokens::SPACE_16)
    .pb(px(88.))
    .child("2. A card on the page, with a line");
let page = div().flex_1().p(tokens::SPACE_24).bg(c.surf_bg).child(card);
let side = div()
    .w(px(150.))
    .p(tokens::SPACE_16)
    .border_r_1()
    .border_color(c.border)
    .bg(c.surf_sidebar)
    .child("1. The window around the page");
div()
    .relative()
    .flex()
    .border_1()
    .border_color(c.border)
    .child(side)
    .child(page)
    .child(over)
```
<!-- end -->

</details>

## Corners

Larger things have rounder corners.

![Three shapes: a row with corners of 4 px, a control or menu with 8 and a card or dialog with 12](images/surfaces-corners-light.png)

## Do and don't

- Do try space first, then a line, then a box.
- Don't put a card in a card.
- Don't open a dialog from a dialog.
