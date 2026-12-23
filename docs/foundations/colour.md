---
title: Colour
group: Foundations
summary: Uses neutral surfaces, one accent, and three colours that say how something is.
related: [theming, status, charts, surfaces]
since: 0.2.0
---

## How it is used

Most of a page is neutral. The accent, a violet, marks what can be pressed and where the user is. Green, amber and red say how
something is. The other colours tell kinds apart and mean nothing by themselves.

![A card with the title Bergen in dark, 3 nights in May in grey, and Pay before Friday in amber](images/colour-example-light.png)

<!-- code: example -->
```rust
let c = Theme::of(cx).c;
div()
    .p(tokens::SPACE_16)
    .rounded(tokens::R_CARD)
    .border_1()
    .border_color(c.border_card)
    .bg(c.surf_card)
    .child(div().text_color(c.fg_strong).child("Bergen"))
    .child(div().text_color(c.fg_muted).child("3 nights in May"))
    .child(div().text_color(c.warn).child("Pay before Friday"))
```
<!-- end -->

Take colours from `Theme::of(cx).c` by what they are for. The same name then has the right colour in dark, and with an accent of
your own.

## Where the colours come from

All of them come from one palette tool: a violet, a gold beside it, and plain greys for everything else, near black in dark and
white in light. `tokens/colours.json` holds them with the step of the palette each was taken from. To change one, take another
step there and do not mix one by eye.

## Surfaces

![Fourteen surfaces, each with its colour, its name and where it is used](images/colour-surfaces-light.png)


## Text

![Six text colours, from strong to muted, with what each is for](images/colour-text-light.png)


## Actions and states

![The main button, the second colour, and the colours for done, soon, changed and failed](images/colour-states-light.png)


## Lines and controls

![Colours of borders, rings, the scroll bar and the switch](images/colour-lines-light.png)


## Hues

For kinds, such as tiles and folders.

![Eight hues: blue, sky, teal, green, amber, orange, magenta and violet](images/colour-hues-light.png)


## Charts

Take `chart1` to `chart6` in this order. `gain` and `loss` are for numbers that went up or down.

![Six colours of lines, gain, loss and the grid](images/colour-charts-light.png)


## Code

![Six colours for words of code](images/colour-code-light.png)


## Do and don't

- Do choose a colour by its name in the theme, and look at the page in light and in dark.
- Do keep the accent for links, focus, the main button and what is chosen.
- Do put a word or an icon beside a colour that says how something is.
- Don't use a colour for decoration, or for a heading.
- Don't use red for something that is only unusual.
- Don't use more than six colours in a chart. Put the rest together as "Other".
