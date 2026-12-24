---
title: Breadcrumbs
group: Navigation
summary: The way from the top to the page that shows.
names: [Breadcrumbs]
related: [tree, page-header]
since: 0.1.0
---

## When to use

- For places inside each other, three levels deep or more, such as folders.

## When not to use

- For one level up, `onBack` of the [page header](page-header.md) is enough.
- To look around in all folders at once, use a [tree](tree.md).

## Example

![Home, Trips and Coast](images/breadcrumbs-example-light.png)

<!-- code: BreadcrumbsSample -->
```kotlin
Breadcrumbs(
    listOf(TabItem("home", "Home"), TabItem("trips", "Trips"), TabItem("coast", "Coast")),
    onOpen = {}
)
```
<!-- end -->

## Variants

### Many levels

A long way starts scrolled to its end, so this page is always in view.

![Five levels, with the first one cut off at the left edge](images/breadcrumbs-many-levels-light.png)

## Do and don't

- Do use the names of the pages.
- Don't show steps of a task as breadcrumbs. They are places, and each one can be opened.

## Accessibility

- Each level but the last is read as a button. The last one is this page and opens nothing.
- Every level can be tapped on 48dp of height.
- A long name is not cut. The whole way scrolls sideways.

## API

### Breadcrumbs

The way to the page that shows, such as the folders above a file; the last item is that page and opens nothing.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<TabItem>` | required | The way to this page, from the top; the last one is this page. |
| `onOpen` | `(String) -> Unit` | required | Gets the `id` of the level that was tapped. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
