---
title: Side drawer
group: Navigation
summary: A list that slides in from the side over the page.
names: [SideDrawer, SideDrawerState, rememberSideDrawer]
related: [page-header, nav-bar, list-row]
since: 0.1.0
---

## When to use

- For places that are too many for a `NavBar`, such as notebooks or folders.
- Open it with `onMenu` of the `PageHeader`.

## When not to use

- For two to five main pages, use a [navigation bar](nav-bar.md).
- For picks and details about the page, use a [sheet](sheet.md).

## Example

![An open drawer with three places, over a list](images/side-drawer-example-light.png)

<!-- code: SideDrawerSample -->
```kotlin
val drawer = rememberSideDrawer()
val scope = rememberCoroutineScope()
var place by remember { mutableStateOf("Garden") }
fun open(name: String) {
    place = name
    scope.launch { drawer.close() }
}
BackHandler(drawer.isOpen) { scope.launch { drawer.close() } }
SideDrawer(
    drawer,
    sheet = {
        listOf("All notes", "Garden", "Trips").forEach { name ->
            ListRow(name, selected = name == place, onClick = { open(name) })
        }
    }
) {
    Column {
        PageHeader(place, onMenu = { scope.launch { drawer.open() } })
        ListRow("Seeds to order", "4 kinds", onClick = {})
        ListRow("Bird box", "Changed today", onClick = {})
    }
}
```
<!-- end -->

## Do and don't

- Do close it when a row is tapped.
- Do mark the place that shows with `selected` on its `ListRow`.
- Do close it with a `BackHandler`, as in the example. Without one, Back leaves the page.
- Don't put settings for the page in it.

## Accessibility

- It opens with a button, never with a swipe alone. A swipe or a tap beside it closes it.
- When animations are off on the phone, it opens without sliding.
- Long names wrap. The drawer is 300dp wide at most.

## API

### SideDrawer

A list that slides in from the side over the page, such as the one `PageHeader` opens with its menu button.

| Name | Type | Default | What it does |
|---|---|---|---|
| `state` | `SideDrawerState` | required | Whether it is open; from `rememberSideDrawer`. |
| `sheet` | `@Composable ColumnScope.() -> Unit` | required | The list in the drawer. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable () -> Unit` | required | The page under it. |

### SideDrawerState

Whether a `SideDrawer` is open; get one from `rememberSideDrawer`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `isOpen` | `Boolean` | `none` | Whether the drawer is open. |
| `open` | `suspend fun()` | `none` | Slides the drawer in. |
| `close` | `suspend fun()` | `none` | Slides the drawer out. |

### rememberSideDrawer

The state for a `SideDrawer`, closed at first.

```kotlin
fun rememberSideDrawer(): SideDrawerState
```
