---
title: Colour
group: Foundations
summary: Mostly grey. One colour for what you can press, and three for status.
also: [color, palette, tokens, contrast]
related: [theming, status, charts, surfaces]
since: 0.2.0
---

## Layers

![Four colours: the window, the page, a card and what is chosen](images/colour-layers-light.png)

## Text

![Four colours: titles, text, descriptions and links](images/colour-words-light.png)

## Status

![Four colours: done in green, soon in amber, failed in red, and the main action in violet](images/colour-status-light.png)

## All colours

Take a colour from `Theme::of(cx).c` by what it is for, and it is right in light and dark.

### By name

Seven colours have the same six parts.

| Part | Example |
|---|---|
| Fill, with `on_fill` on it | `success` |
| Text | `text_success` |
| Background | `background_success` |
| Strong background | `background_strong_success` |
| Border | `border_success` |
| Strong border | `border_strong_success` |

The others are `primary`, `highlight`, `info`, `warning`, `danger` and `neutral`. The fills of `primary` and `info` are special: use `on_primary` on the first, and the second is `info_fill`.

### Surfaces

A message bubble or a quiet card has no edge, so take `background_quiet`. In light mode `field` can be as white as the page.

![Eighteen surfaces, each with its colour, its name and where it is used](images/colour-surfaces-light.png)

### Text

![Six text colours, from strong to muted, with what each is for](images/colour-text-light.png)

### Actions and states

![The main button, the chosen tab, and the colours for done, soon, changed and failed](images/colour-states-light.png)

A filled button gets another shade while it is pressed. Others get a line inside their edge.

### Lines and controls

![Colours of borders, rings, the scroll bar and the switch](images/colour-lines-light.png)

### Kinds of things

![Eight hues: blue, sky, teal, green, amber, orange, magenta and violet](images/colour-hues-light.png)

### Charts

Take the six in this order, and join the rest as "Other".

![Six colours of lines, gain, loss and the grid](images/colour-charts-light.png)

### Heat maps

![Three reds for a loss, grey for no change, three greens for a gain, and the text on them](images/colour-heat-light.png)

### Code

![Six colours for words of code](images/colour-code-light.png)

### Terminal

![The sixteen colours of a terminal](images/colour-terminal-light.png)
