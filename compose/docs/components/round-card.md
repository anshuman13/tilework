---
title: Round card
group: Content
summary: Options in a sheet with round corners.
names: [RoundCard, RoundRow, RoundChip]
related: [sheet, list-row, menu]
since: 0.6.0
---

## When to use

- In a `Sheet` with `round`, for how a list shows.

## When not to use

- On a page with settings, use a `SettingsRow` of a [list row](list-row.md).

## Example

![Grouping with the value Day, and Show weekends with a switch](images/round-card-example-light.png)

<!-- code: RoundCardSample -->
```kotlin
var weekends by remember { mutableStateOf(true) }
RoundCard {
    RoundRow("Grouping", value = "Day", line = false, onClick = {})
    RoundRow("Show weekends", on = weekends, onToggle = { weekends = it })
}
```
<!-- end -->

## Variants

### Chips

For what may show or not. Put them side by side.

![A filled chip Time and an empty chip Place](images/round-card-chips-light.png)

<!-- code: RoundChipSample -->
```kotlin
var time by remember { mutableStateOf(true) }
RoundChip("Time", time, { time = it })
```
<!-- end -->

## Do and don't

- Do put options that belong together in one card.
- Do pass `line = false` to the first row.

## Accessibility

- A row with `onToggle` is read as a switch, and a chip as a checkbox.

## API

### RoundCard

Rows that belong together in a sheet with round corners.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | The `RoundRow`s. |

### RoundRow

A row of a `RoundCard`: a name with its value, which a tap changes. With `onToggle` it is a switch.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | What it sets. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `value` | `String?` | `null` | The value it has now. |
| `icon` | `String?` | `null` | The name of an icon before the label. |
| `tint` | `Color?` | `null` | The colour of the icon; null for the usual one. |
| `line` | `Boolean` | `true` | Parts it from the row above; false for the first one. |
| `on` | `Boolean` | `false` | Whether the switch is on. |
| `onToggle` | `((Boolean) -> Unit)?` | `null` | Turns the row into a switch. |
| `onClick` | `(() -> Unit)?` | `null` | Opens the values, such as a `Menu`. |
| `end` | `(@Composable RowScope.() -> Unit)?` | `null` | What stands at the end in place of a value. |

### RoundChip

Something that shows or does not, such as a property of the rows of a list. Put several side by side.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | What it is. |
| `on` | `Boolean` | required | Whether it shows. |
| `onChange` | `(Boolean) -> Unit` | required | Gets whether it shows now. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
