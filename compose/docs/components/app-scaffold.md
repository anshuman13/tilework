---
title: App scaffold
group: Layout
summary: The frame of a screen: the page, the bar at the bottom and the place for toasts.
names: [AppScaffold]
related: [page-header, nav-bar, toast]
since: 0.1.0
---

## When to use

- Once for each screen, inside the `TileworkTheme`.

## When not to use

- For a part of a page, use a [panel](card.md) or a [group](card.md).

## Example

![A page with the title Notes, three rows and a navigation bar](images/app-scaffold-example-light.png)

<!-- code: AppScaffoldSample -->
```kotlin
var page by remember { mutableStateOf("Notes") }
val pages = listOf("Notes" to "note", "Week" to "calendar")
AppScaffold(
    bottomBar = {
        NavBar(
            pages.map { (name, icon) ->
                RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
            }
        )
    }
) { inset ->
    Column(Modifier.padding(inset)) {
        PageHeader(page)
        ListRow("Garden plan", "Changed today", onClick = {})
        ListRow("Shopping", "4 items", onClick = {})
        ListRow("Trip to the coast", "Two nights", onClick = {})
    }
}
```
<!-- end -->

## Do and don't

- Do put the padding that `content` gets around the page. It keeps the page clear of the bars.
- Do pass your own `toast` when other parts of the app raise toasts.
- Don't place one scaffold in another.

## Accessibility

- A toast shows above the bar at the bottom, and above every box marked with `aboveSnacks` on the same `floor`.

## API

### AppScaffold

The frame of a screen: the page, a bar at the bottom, and the place where snacks from `toast` show.

| Name | Type | Default | What it does |
|---|---|---|---|
| `toast` | `SnackState` | `remember { SnackState() }` | Which toast shows; share it with what raises one. |
| `floor` | `SnackFloor` | `remember { SnackFloor() }` | The input boxes a toast stays above. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `bottomBar` | `@Composable () -> Unit` | `{}` | The bar at the bottom, usually a `NavBar`. |
| `content` | `@Composable (PaddingValues) -> Unit` | required | The page; put the padding it gets around it. |
