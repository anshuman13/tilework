---
title: Tabs
group: Navigation
summary: Switches between the views of one page.
names: [Tabs, TabItem]
related: [segmented-control, nav-bar, filter-sheet]
since: 0.1.0
---

## When to use

- For parts of one thing that people look at one at a time, such as Open and Done.

## When not to use

- To change how the same rows show, use a [segmented control](segmented-control.md).
- For the main pages of the app, use a [navigation bar](nav-bar.md).
- To filter a list, use [chips](chip.md).

## Example

![Open and Done above two tasks](images/tabs-example-light.png)

<!-- code: TabsSample -->
```kotlin
var tab by remember { mutableStateOf("open") }
Column {
    Tabs(listOf(TabItem("open", "Open"), TabItem("done", "Done")), tab, { tab = it })
    if (tab == "open") {
        ListRow("Order the seeds", "Before Friday")
        ListRow("Paint the fence", "Two boards left")
    } else {
        ListRow("Dig the bed", strike = true)
    }
}
```
<!-- end -->

## Variants

### More than fit

A long row scrolls sideways. It does not scroll to the chosen one by itself.

![Five tabs that run over the edge of the screen](images/tabs-more-than-fit-light.png)

### Plain

Without lines, for right under a page header. Set `plain`.

![Two tabs without lines under the title Tasks](images/tabs-plain-light.png)

<!-- code: TabsPlainSample -->
```kotlin
val items = listOf(TabItem("open", "Open"), TabItem("done", "Done"))
var tab by remember { mutableStateOf("open") }
Column {
    PageHeader("Tasks")
    Tabs(items, tab, { tab = it }, plain = true)
}
```
<!-- end -->

### Pills

For up to seven views that all have to be in sight. Set `pills`, and what does not fit goes on a second line.

![Six pills on two lines, with Garden chosen](images/tabs-pills-light.png)

<!-- code: TabsPillsSample -->
```kotlin
val views = listOf("All", "Garden", "House", "Trips", "Bills", "Later").map { TabItem(it, it) }
var shown by remember { mutableStateOf("Garden") }
Tabs(views, shown, onSelect = { shown = it }, pills = true)
```
<!-- end -->

### With a filter button

The chosen pill holds the button that filters its list. It has a colour while a filter is on.

![Open 4 with a filter button in one pill, then Done and All](images/tabs-with-a-filter-button-light.png)

<!-- code: TabsFilterSample -->
```kotlin
var view by remember { mutableStateOf("open") }
val views = listOf(TabItem("open", "Open", count = 4), TabItem("done", "Done"), TabItem("all", "All"))
Tabs(views, view, { view = it }, pills = true, filtered = true, onFilter = {})
```
<!-- end -->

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
| `pills` | `Boolean` | `false` | Marks it with a fill, and puts what does not fit on a second line, so every view is in sight. |
| `filtered` | `Boolean` | `false` | Whether a filter is on, which colours the button of `onFilter`. |
| `filters` | `Int` | `0` | How many filters are on; shows after that button. |
| `onFilter` | `(() -> Unit)?` | `null` | Puts a filter button in the chosen pill; open a `FilterSheet` here. |

### TabItem

One tab of `Tabs`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What the callback gets when this is tapped. |
| `label` | `String` | required | The name that shows. |
| `count` | `Int?` | `null` | How many things it holds; shows after the name in a pill. |
