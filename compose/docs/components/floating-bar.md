---
title: Floating bar
group: Navigation
summary: The main pages of the app as icons, in a bar over the foot of the page.
names: [FloatingBar]
related: [nav-bar, side-drawer, tabs]
since: 0.4.0
---

## When to use

- For an app that people use all day, in which the list should have the whole screen.

## When not to use

- For an app people open now and then, use a [navigation bar](nav-bar.md). Its words need no learning.
- For the views of one page, use [tabs](tabs.md).

## Example

![A round bar with Notes chosen, two other icons and an arrow, and a round search button beside it](images/floating-bar-example-light.png)

<!-- code: FloatingBarSample -->
```kotlin
var page by remember { mutableStateOf("Notes") }
fun item(name: String, icon: String) = RailItem(name, page == name, { page = name }) { TileworkIcon(icon) }
FloatingBar(
    listOf(item("Notes", "note"), item("Week", "calendar"), item("Tasks", "checklist")),
    more = listOf(item("Trips", "globe"), item("Settings", "gear")),
    action = RailItem("Search", selected = false, onClick = {}) { TileworkIcon("search") }
)
```
<!-- end -->

## Variants

### Three pages and more

On one of the other pages, the last button shows the icon of that page.

![The last button shows a globe beside its arrow](images/floating-bar-three-pages-and-more-light.png)

### Only the bar

Without other pages and without an action beside it.

![A bar with three icons](images/floating-bar-only-the-bar-light.png)

## Do and don't

- Do put at most four pages in the bar, and the others in `more`.
- Do leave room under the page, so its last row can scroll above the bar.
- Do keep the same action beside it on all pages.
- Don't use an icon that needs its word to be understood.

## Accessibility

- TalkBack reads the name of each page and says which one shows.
- Each icon has a touch area of 48dp.

## API

### FloatingBar

The main pages of the app in a bar that floats over the foot of the page, as icons without words. The pages that do not fit open from its last button. Put it at the bottom of a `Box` around the page. For an app that people open now and then, a `NavBar` with words is easier.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<RailItem>` | required | The main pages, three or four. The bar shows their icons, and TalkBack reads their names. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `more` | `List<RailItem>` | `emptyList()` | The other pages, in a menu that opens from the last button. |
| `action` | `RailItem?` | `null` | What people do most on every page, such as a search, in a round button beside the bar. |
