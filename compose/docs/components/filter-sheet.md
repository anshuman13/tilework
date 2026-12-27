---
title: Filter sheet
group: Overlays
summary: All that a list can be filtered by, and what is on now.
names: [FilterSheet, FilterItem]
related: [tabs, search-field, picker]
since: 0.4.0
---

## When to use

- For a list that people narrow by more than one property.

## When not to use

- For two or three filters that are always the same, use [chips](chip.md).
- To find something by its name, use a [search field](search-field.md).

## Example

![A sheet called Filters with State, which is on, Trip and Day](images/filter-sheet-example-light.png)

<!-- code: FilterSheetSample -->
```kotlin
var open by remember { mutableStateOf(false) }
Button("Filter", onClick = { open = true })
if (open) {
    val filters = listOf(
        FilterItem("State", "mark-half", value = "Planned, Started") {},
        FilterItem("Trip", "hexagon") {},
        FilterItem("Day", "calendar") {}
    )
    FilterSheet(filters, onDismiss = { open = false }, onClear = {})
}
```
<!-- end -->

## Do and don't

- Do show the values that are on under the name of the property.
- Do change the list behind the sheet at once.
- Do colour the button that opens it while a filter is on.
- Don't hide that a list is filtered when it is empty. Offer to clear the filters there.

## Accessibility

- TalkBack reads the name of a property with the values that are on.

## API

### FilterSheet

All that a list can be filtered by, with what is on now. A tap on one opens a `Picker` with its values. Open it from the filter button of `Tabs` or of a `SearchField`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `filters` | `List<FilterItem>` | required | The properties, the most used first. |
| `onDismiss` | `() -> Unit` | required | Runs when the sheet is closed. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onClear` | `(() -> Unit)?` | `null` | Takes all filters away; null while none is on. |
| `search` | `Boolean` | `false` | Puts a search field over them, for more than fit on the screen. |

### FilterItem

One thing a list can be filtered by, in a `FilterSheet`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name of the property. |
| `icon` | `String?` | `null` | The name of an icon before it. |
| `value` | `String?` | `null` | The values it is filtered by now, as text; null while it is off. |
| `onClick` | `() -> Unit` | required | Opens the `Picker` with its values. |
