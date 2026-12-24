---
title: Navigation rail
group: Navigation
summary: The main pages of the app, at the side of a wide screen.
names: [NavRail]
related: [nav-bar, side-drawer]
since: 0.1.0
---

## When to use

- On a tablet, a folded-out phone or a phone on its side, in place of a `NavBar`.

## When not to use

- On a phone held upright, use a [`NavBar`](nav-bar.md).
- For more than about seven pages, use a [`SideDrawer`](side-drawer.md).

## Example

<!-- code: NavRailSample -->
```kotlin
var page by remember { mutableStateOf("Notes") }
NavRail(
    listOf(
        RailItem("Notes", page == "Notes", { page = "Notes" }) { TileworkIcon("note") },
        RailItem("Week", page == "Week", { page = "Week" }) { TileworkIcon("graph") }
    ),
    Modifier.height(Tokens.scrollMid)
)
```
<!-- end -->

## Variants

![A rail with three pages under each other](images/nav-rail-three-pages-light.png)

## Do and don't

- Do use the same items in the same order as in the `NavBar`, from one list of `RailItem`.
- Do put the rail and the page in a `Row`. An `AppScaffold` only has a place for a bar at the bottom.
- Don't show a rail and a bar at the same time.

## Accessibility

- TalkBack reads each item as a tab and says which one is chosen.
- The name stays under the icon at all times. Keep it to one word.

## API

### NavRail

The main pages of the app at the side of a wide screen.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<RailItem>` | required | The main pages. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
