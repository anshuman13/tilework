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

![Zoom in and Zoom out, a line, and Show pins, which is on](images/toolbar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
toolbar("tools", "Map tools", &c)
    .child(IconButton::new("zoom-in", "Zoom in", "add"))
    .child(IconButton::new("zoom-out", "Zoom out", "remove"))
    .child(Divider::new().upright())
    .child(IconButton::new("pins", "Show pins", "pinned").on(true))
```
<!-- end -->

</details>

## When to use

- Over a map or a document, for tools people use again and again

## When not to use

- A filled button in the title bar, for the main action
- Chips, for filters

## Do and don't

- Do keep a disabled tool in its place, with a `tip` that says why.
- Don't fill the row. Put the rest in `menu::more`. In a narrow page the tools take a second line.

## Keyboard

Tab enters and leaves the row, and the arrow keys move between the tools. They pass a disabled one without a `tip`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `toolbar(id, label, c)` | A row of tools over what they work on. Part them with `Divider::upright`, and push the last ones to the right with `div().flex_1()`. Tools without room go on another line. Tab goes in and out of it, and ←, →, Home and End move between its tools. `label` is what a screen reader calls it. |
| `Toolbar` | Tools in a row, made with `toolbar`. |
<!-- end -->

</details>
