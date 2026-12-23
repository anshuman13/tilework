---
title: Surfaces and corners
group: Foundations
summary: Shows what lies on what with colour and lines, and keeps shadows for what floats.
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

In dark a shadow is hard to see. There, what lies higher is lighter.

## Corners

![Five squares with corners of 4, 8 and 12 px](images/surfaces-corners-light.png)


What is larger has rounder corners. Something that fills a rounded box to its edge needs the same corners, and
`kit::round_ends` gives them to the first and last row of a card.

## Do and don't

- Do put a group of rows in one `kit::list` and let thin lines part them.
- Do use space before a line, and a line before a box.
- Don't put a card in a card.
- Don't give a shadow to something that lies in the page.
- Don't open a dialog from a dialog.
