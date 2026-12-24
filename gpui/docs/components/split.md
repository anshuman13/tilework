---
title: Split
group: Layout
summary: Shows two panes with a line between them that the user can move.
names: [split, Split]
also: [splitter, resizable, split view, panes]
related: [sidebar, sheet, page]
since: 0.2.0
---

## Example

![A list of 140px beside the trip](images/split-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let panes = split("panes", pane("The list"), pane("The trip"))
    .size(px(140.))
    .within(px(100.), px(320.));
```
<!-- end -->

</details>

## Variants

![The map with a pane Details at the right](images/split-end-light.png)

<details>
<summary>Code</summary>

<!-- code: end-pane -->
```rust
let panes = split("details", pane("Details"), pane("The map"))
    .size(px(140.))
    .within(px(120.), px(320.))
    .at_end();
```
<!-- end -->

</details>

![The trip with a pane under it](images/split-down-light.png)

<details>
<summary>Code</summary>

<!-- code: down -->
```rust
let panes = split("log", pane("What happened"), pane("The trip"))
    .size(px(80.))
    .down()
    .at_end();
```
<!-- end -->

</details>

## When to use

- For a list beside what is chosen in it
- For details at the right, or a log under the page

## When not to use

- `flex_1` on both, for two equal parts
- A sheet, for a quick look

## Do and don't

- Do set the limits with `within`.
- Do keep the size with `on_resize`.
- Do set the window's smallest size, or panes are cut.

## Accessibility

- Tab stops at the line between the two panes, and the arrow keys along its way move it.
- Home makes the pane as small as `within` allows, and End as large.
- A screen reader is told the size.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `split(id, pane, rest)` | `pane` beside `rest`, with a line between them that the user drags. Tab reaches the line, and the arrow keys along its way move it. Home makes the pane as small as it goes, and End as large. The pane keeps its size when the window grows, and the rest takes the room. |
| `Split` | Two panes with a line between them that the user moves. Made with `split`. |
| `.size(size)` | How big the pane is at first: 240px without it. |
| `.within(least, most)` | The smallest and largest the user can make the pane. |
| `.at_end()` | The pane is at the right, or at the foot with `down`: for details of what the rest shows. |
| `.down()` | One pane is above the other. |
| `.on_resize(done)` | Runs after a drag or a key with the new size of the pane, to keep it for the next start. |
<!-- end -->

</details>
