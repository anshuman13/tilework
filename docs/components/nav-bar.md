---
title: Navigation bar
group: Navigation
summary: The main pages of the app, at the bottom of a phone.
names: [NavBar, RailItem, BadgedIcon]
related: [nav-rail, side-drawer, tabs, app-scaffold]
since: 0.1.0
---

## When to use

- For two to five pages of equal weight that people switch between often.

## When not to use

- For more than five pages, or pages that are rarely opened, use a [`SideDrawer`](side-drawer.md).
- On a wide screen, use a [`NavRail`](nav-rail.md). It takes the same items.
- For the views of one page, use [`Tabs`](tabs.md).

## Example

<!-- code: NavBarSample -->
```kotlin
var page by remember { mutableStateOf("Notes") }
NavBar(
    listOf(
        RailItem("Notes", page == "Notes", { page = "Notes" }) { TileworkIcon("note") },
        RailItem("Week", page == "Week", { page = "Week" }) { TileworkIcon("graph") }
    )
)
```
<!-- end -->

## Variants

![A bar with Notes chosen, Calendar with a badge that says 3, and Settings](images/nav-bar-three-pages-light.png)

`BadgedIcon` puts a `Badge` on the corner of an icon.

<!-- code: BadgedIconSample -->
```kotlin
BadgedIcon(badge = { Badge("3", BadgeTone.New) }) { TileworkIcon("bell", desc = "3 new messages") }
```
<!-- end -->

## Do and don't

- Do give every item an icon and one short word.
- Do keep the bar in place on all main pages, with the items in the same order.
- Don't put an action in it. Use a `Fab`.
- Don't put a badge on every item. It is for what needs a look.

## Accessibility

- TalkBack reads each item as a tab and says which one is chosen.
- The name stays under the icon at all times, so nobody has to guess.

## API

### NavBar

The two to five main pages of the app at the bottom of a phone; use `NavRail` on a wide screen.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<RailItem>` | required | The main pages, two to five. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### RailItem

One page in a `NavRail`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name under the icon. |
| `selected` | `Boolean` | required | Whether this is the page that shows. |
| `onClick` | `() -> Unit` | required | Runs when the item is tapped. |
| `icon` | `@Composable () -> Unit` | required | Draws the icon, usually an `TileworkIcon`. |
| `label` | `String,` | `none` | The name under the icon. |
| `selected` | `Boolean,` | `none` | Whether this is the page that shows. |
| `onClick` | `() -> Unit,` | `none` | Runs when the item is tapped. |
| `icon` | `@Composable () -> Unit` | `none` | Draws the icon, usually an `TileworkIcon`. |

### BadgedIcon

An icon with a `Badge` on its corner.

| Name | Type | Default | What it does |
|---|---|---|---|
| `badge` | `@Composable () -> Unit` | required | The `Badge` on the corner. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `icon` | `@Composable () -> Unit` | required | The icon. |
