---
title: Window bar
group: Layout
summary: Draws the bar at the top of a window in place of the system's.
names: [window_bar]
also: [titlebar, title bar, window controls]
related: [toolbar, status-bar, document-tabs]
since: 0.2.0
---

## Example

![A bar with room for the window buttons, the title Trips, and Search at the right](images/window-bar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let bar = window_bar("Trips", &c).child(IconButton::new("find", "Search", "search"));
```
<!-- end -->

</details>

## When to use

- To put a search field, tabs or buttons in the bar

## When not to use

- The system's bar, for only a title

## Do and don't

- Do open the window with gpui-kit's `TitleBar::window_options()`, or a second bar shows.
- Do leave some of it empty, to move the window with.
- Don't put the main action here.

## Accessibility

Tab reaches the buttons in it, which have names.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `window_bar(title, c)` | The bar at the top of a window that draws its own: it moves the window, keeps room for the system's window buttons and draws them where the system does not. Open the window with gpui-kit's `TitleBar::window_options()`. Children go after the title, which is cut before them and then shows in full in a tooltip. |
<!-- end -->

</details>
