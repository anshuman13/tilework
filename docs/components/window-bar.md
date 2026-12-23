---
title: Window bar
group: Layout
summary: The bar at the top of a window that draws its own.
names: [window_bar]
related: [toolbar, status-bar, document-tabs]
since: 0.2.0
---

## When to use

- When a search field, tabs or buttons should stand in the bar of the window.

## When not to use

- When the bar would only show a title. The system's own bar does that.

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

- Do open the window with the `TitleBar::window_options()` of gpui-kit, or the system draws a second bar.
- Do leave some of the bar empty. People move the window with it.
- Don't put the main action here. It belongs to the page.

## Accessibility

- The buttons in it have names and are reached with Tab.
- The window buttons are the system's, with the names and keys people know.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `window_bar(title, c)` | The bar at the top of a window that draws its own: it moves the window, keeps room for the system's window buttons and draws them where the system does not. Open the window with gpui-kit's `TitleBar::window_options()`. Children stand after the title. |
<!-- end -->
