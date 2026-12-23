---
title: Window bar
group: Layout
summary: Draws the bar at the top of a window in place of the system's.
names: [window_bar]
related: [toolbar, status-bar, document-tabs]
since: 0.2.0
---

## When to use

- To put a search field, tabs or buttons in the bar.

## When not to use

- For only a title, use the system's bar.

## Example

![A bar with room for the window buttons, the title Trips, and Search and Settings at the right](images/window-bar-example-light.png)

<!-- code: example -->
```rust
let bar = window_bar("Trips", &c)
    .child(IconButton::new("find", "Search", "search"))
    .child(IconButton::new("settings", "Settings", "settings-gear"));
```
<!-- end -->

## Do and don't

- Do open the window with gpui-kit's `TitleBar::window_options()`, or a second bar shows.
- Do leave some of it empty, to move the window with.
- Don't put the main action here.

## Accessibility

- Tab reaches the buttons in it, which have names.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `window_bar(title, c)` | The bar at the top of a window that draws its own: it moves the window, keeps room for the system's window buttons and draws them where the system does not. Open the window with gpui-kit's `TitleBar::window_options()`. Children go after the title. |
<!-- end -->
