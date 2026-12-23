---
title: Surfaces and corners
group: Foundations
summary: Colour and lines separate the layers of a window. Only menus, dialogs and toasts have a shadow.
related: [colour, card, dialog, layout]
since: 0.2.0
---

## Three layers

![A grey side list, a white page with a card in a thin line, and a box with a shadow over both](images/surfaces-layers-light.png)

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

| Layer | What is in it | How it shows |
| --- | --- | --- |
| Window | bars and the side list | `surf_chrome` and `surf_sidebar`, a line to the page |
| Page | text, cards and lists | `surf_bg`, and `surf_card` with `border_card` |
| Over the page | menus, dialogs, toasts | `surf_overlay` with a line and a shadow |

In dark, higher layers are lighter.

## Corners

![Five squares with corners of 4, 8 and 12 px](images/surfaces-corners-light.png)

Larger things have rounder corners. `kit::round_ends` rounds the first and last row of a card.

## Do and don't

- Do try space first, then a line, then a box.
- Don't put a card in a card.
- Don't open a dialog from a dialog.
