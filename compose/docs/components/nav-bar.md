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

- For more than five pages, or pages that are rarely opened, use a [side drawer](side-drawer.md).
- On a wide screen, use a [navigation rail](nav-rail.md). It takes the same items.
- For the views of one page, use [tabs](tabs.md).

## Example

![A bar with Notes chosen, Week and Settings](images/nav-bar-example-light.png)

<!-- code: NavBarSample -->
```kotlin
var page by remember { mutableStateOf("Notes") }
val pages = listOf("Notes" to "note", "Week" to "calendar", "Settings" to "gear")
NavBar(
    pages.map { (name, icon) ->
        RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
    }
)
```
<!-- end -->

## Variants

### With a badge

For a page with something new in it. A `BadgedIcon` puts a `Badge` on the corner of the icon.

![Messages with a 3 on the corner of its icon](images/nav-bar-with-a-badge-light.png)

<!-- code: BadgedIconSample -->
```kotlin
NavBar(
    listOf(
        RailItem("Notes", selected = true, onClick = {}) { TileworkIcon("note") },
        RailItem("Messages", selected = false, onClick = {}) {
            BadgedIcon(badge = { Badge("3", BadgeTone.New) }) {
                TileworkIcon("mail", desc = "3 new messages")
            }
        }
    )
)
```
<!-- end -->

## Do and don't

- Do give every item an icon and one short word.
- Do keep the bar in place on all main pages, with the items in the same order.
- Do go to the top of the page when the chosen item is tapped again.
- Don't put an action in it. Use a `Fab`.
- Don't put a badge on every item. It is for what needs a look.

## Accessibility

- TalkBack reads each item as a tab and says which one is chosen.
- The name stays under the icon at all times, so nobody has to guess. A large text shrinks to fit there.
- Say in the `desc` of an icon what its badge counts: "3 new messages".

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

### BadgedIcon

An icon with a `Badge` on its corner.

| Name | Type | Default | What it does |
|---|---|---|---|
| `badge` | `@Composable () -> Unit` | required | The `Badge` on the corner. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `icon` | `@Composable () -> Unit` | required | The icon. |
