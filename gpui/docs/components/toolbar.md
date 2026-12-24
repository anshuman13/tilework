---
title: Toolbar
group: Controls
summary: Shows a row of tools above the content they work on.
names: [toolbar, Toolbar]
also: [action bar, app bar, button bar]
related: [icon-button, divider, window-bar]
since: 0.2.0
---

## Example

![A bar with Zoom in, Zoom out, a line and Show pins, which is on. Under it is a list of three places](images/toolbar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let tools = toolbar("tools", "Map tools", &c)
    .child(IconButton::new("zoom-in", "Zoom in", "add"))
    .child(IconButton::new("zoom-out", "Zoom out", "remove"))
    .child(Divider::new().upright())
    .child(IconButton::new("pins", "Show pins", "pinned").on(true));
let places = [("Harbour House", "Hotel"), ("Opera", "Museum"), ("Old Mill", "Dinner")]
    .map(|(name, kind)| Moment::new(name).when(kind).icon("location"));
```
<!-- end -->

</details>

## When to use

- Over a map or a document, for tools people use again and again

## When not to use

- For the main action, use a filled [button](button.md) in the title bar.
- For filters, use [chips](chip.md).

## Do and don't

- Do keep a disabled tool in its place, with a `tip` that says why.
- Do put the tools people use least in `menu::more`.
- Don't fill the row. In a narrow page the tools take a second line.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves into the row, and then out of it. |
| <kbd>←</kbd>, <kbd>→</kbd> | Moves between the tools, past a disabled one without a `tip`. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses the tool. |

## Accessibility

Give the bar a name, such as "Map tools". A screen reader says it on the way in.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `toolbar(id, label, c)` | A row of tools over what they work on. Part them with `Divider::upright`, and push the last ones to the right with `div().flex_1()`. Tools without room go on another line. Tab goes in and out of it, and ←, →, Home and End move between its tools. `label` is what a screen reader calls it. |

### Toolbar

Tools in a row, made with `toolbar`.
<!-- end -->

</details>
