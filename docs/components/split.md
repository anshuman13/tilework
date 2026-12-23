---
title: Split
group: Layout
summary: Two panes with a line between them that the user drags.
names: [split, Split]
related: [sidebar, sheet, page]
since: 0.2.0
---

## When to use

- For a list beside what is chosen in it.
- For details of what is on the page, at the right with `at_end`.
- For a log or a terminal under the page, with `down`.

## When not to use

- For two parts that need the same room. Give both `flex_1`.
- For something people look at once. That is a sheet.

## Example

![A list of 200px beside the trip](images/split-example-light.png)

<!-- code: example -->
```rust
let panes = split("panes", pane("The list"), pane("The trip"))
    .size(px(200.))
    .within(px(140.), px(320.))
    .on_resize(|size, _, _| println!("keep {size}"));
```
<!-- end -->

## Variants

With `at_end` the pane stands at the right.

![The map with a pane Details at the right](images/split-end-light.png)

<!-- code: end-pane -->
```rust
let panes = split("details", pane("Details"), pane("The map"))
    .size(px(180.))
    .at_end();
```
<!-- end -->

With `down` the panes stand over each other.

![The trip with a pane under it](images/split-down-light.png)

<!-- code: down -->
```rust
let panes = split("log", pane("What happened"), pane("The trip"))
    .size(px(80.))
    .within(px(60.), px(140.))
    .down()
    .at_end();
```
<!-- end -->

## Do and don't

- Do set a least and a most with `within`, so neither pane gets too small to use.
- Do keep the size with `on_resize`, and start with it the next time.
- Do give a pane a button that closes it, when people can work without it.
- Don't put more than three panes beside each other.

## Accessibility

- The line can only be dragged. Nothing may be out of reach when a pane has its first size.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `split(id, pane, rest)` | `pane` beside `rest`, with a line between them that the user drags. The pane keeps its size when the window grows, and the rest takes the room. |
| `Split` | Two panes with a line between them that the user drags. Made with `split`. |
| `.size(size)` | How big the pane is at first: 240px without it. |
| `.within(least, most)` | The smallest and largest the user can make the pane. |
| `.at_end()` | The pane stands at the right, or at the foot with `down`: for details of what the rest shows. |
| `.down()` | The panes stand over each other. |
| `.on_resize(done)` | Runs after a drag with the new size of the pane, to keep it for the next start. |
<!-- end -->
