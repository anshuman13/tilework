---
title: Tabs
group: Navigation
summary: Switches between the views of one page.
names: [Tabs, TabItem]
related: [segmented-control, nav-bar]
since: 0.1.0
---

## When to use

- For parts of one thing that people look at one at a time, such as Open and Done.

## When not to use

- To change how the same rows show, use a [`SegmentedControl`](segmented-control.md).
- For the main pages of the app, use a [`NavBar`](nav-bar.md).
- To filter a list, use chips in a [`ChipRow`](chip.md).

## Example

<!-- code: TabsSample -->
```kotlin
var tab by remember { mutableStateOf("open") }
Column {
    Tabs(listOf(TabItem("open", "Open"), TabItem("done", "Done")), tab, { tab = it })
    ListRow(if (tab == "open") "Seeds to order" else "Paint for the hall")
}
```
<!-- end -->

## Variants

![Two tabs with the first one chosen](images/tabs-two-light.png)

### More than fit

![Five tabs that run over the edge of the screen](images/tabs-more-than-fit-light.png)

They scroll sideways.

The `Tabs` do not scroll to the chosen one by themselves.

### Plain

![Two tabs without lines, the chosen one in heavier text](images/tabs-plain-light.png)

Without lines, for right under a page header.

Set `plain` to leave out the lines.

## Do and don't

- Do keep each name to one or two words.
- Do put the most used view first.
- Do keep the scroll position of each view.
- Do keep the tab of a view that is empty, and show an `EmptyState` in it.
- Don't place tabs in tabs.

## Accessibility

- TalkBack reads each one as a tab and says which one is chosen.
- The chosen tab has a line under it, or heavier text with `plain`, as well as a stronger colour.
- A name stays on one line at every text size, and the row scrolls.

## API

### Tabs

Switches between views of one page; the row scrolls when the tabs do not fit.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<TabItem>` | required | The views, in the order they show. |
| `selected` | `String?` | required | The `id` of the view that shows. |
| `onSelect` | `(String) -> Unit` | required | Gets the `id` of the tab that was tapped. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `plain` | `Boolean` | `false` | Marks the chosen tab with heavier text only, without lines. |

### TabItem

One tab of `Tabs`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What the callback gets when this is tapped. |
| `label` | `String` | required | The name that shows. |
