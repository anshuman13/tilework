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

![A list of three trips beside the plan for Oslo, which is chosen, with the pointer on the line between them](images/split-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let panes = split("panes", trips(cx), oslo(cx))
    .size(px(140.))
    .within(px(100.), px(320.));
```
<!-- end -->

</details>

## Variants

### At the right

For details that people open and close, `at_end` puts the pane with the fixed size at the right.

![The plan for Oslo with the hotel in a pane at the right](images/split-end-light.png)

<details>
<summary>Code</summary>

<!-- code: end-pane -->
```rust
let panes = split("details", hotel(cx), oslo(cx))
    .size(px(240.))
    .within(px(200.), px(320.))
    .at_end();
```
<!-- end -->

</details>

### Underneath

For a log or a preview, `down` with `at_end` puts the pane under the page.

![The plan for Oslo with its history in a pane under it](images/split-down-light.png)

<details>
<summary>Code</summary>

<!-- code: down -->
```rust
let panes = split("log", log(), oslo(cx))
    .size(px(100.))
    .within(px(80.), px(160.))
    .down()
    .at_end();
```
<!-- end -->

</details>

## When to use

- For a list beside what is chosen in it
- For details at the right, or a log under the page

## When not to use

- For two equal parts that nobody resizes, give both `flex_1`.
- For a quick look, use a [sheet](sheet.md).
- For the pages of the app, use the [sidebar](sidebar.md).

## Do and don't

- Do set the limits with `within`.
- Do keep the size with `on_resize`.
- Don't let the window get smaller than its panes, or they are cut.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the line between the panes. |
| <kbd>←</kbd>, <kbd>→</kbd>, <kbd>↑</kbd>, <kbd>↓</kbd> | Moves the line, along its way. |
| <kbd>Home</kbd>, <kbd>End</kbd> | Makes the pane as small or as large as `within` allows. |

## Accessibility

A screen reader is told the size of the pane.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `split(id, pane, rest)` | `pane` beside `rest`, with a line between them that the user drags. Tab reaches the line, and the arrow keys along its way move it. Home makes the pane as small as it goes, and End as large. The pane keeps its size when the window grows, and the rest takes the room. |

### Split

Two panes with a line between them that the user moves. Made with `split`.

| Name | What it does |
| --- | --- |
| `.size(size)` | How big the pane is at first: 240px without it. |
| `.within(least, most)` | The smallest and largest the user can make the pane. |
| `.at_end()` | The pane is at the right, or at the foot with `down`: for details of what the rest shows. |
| `.down()` | One pane is above the other. |
| `.on_resize(done)` | Runs after a drag or a key with the new size of the pane, to keep it for the next start. |
<!-- end -->

</details>
