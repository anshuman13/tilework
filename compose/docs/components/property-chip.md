---
title: Property chip
group: Content
summary: What is known of a row or a page, such as its project.
names: [PropChip, PropPanel, DoneRing]
related: [tag, picker, list-row]
since: 0.4.0
---

## When to use

- Under a row, for the one to three things that people compare.
- On the page of one thing, to see and change what is known of it.

## When not to use

- For a state in a colour, use a [tag](tag.md).
- To filter a list, use a [chip](chip.md).
- For many facts that only tell, use a [key-value list](key-value-list.md).

## Example

![A row with Booked, 2 of 4 and Lofoten under its title](images/property-chip-example-light.png)

<!-- code: PropChipSample -->
```kotlin
ListRow("Night train to the coast", "Leaves at 23:05", below = {
    PropChip("Booked", icon = "mark-done", tint = palette.ok)
    PropChip("2 of 4", done = 0.5f)
    PropChip("Lofoten", icon = "hexagon")
})
```
<!-- end -->

## Variants

### On a page

A `PropPanel` holds the chips that a tap changes. One without a value is muted.

![Booked, Lofoten and a muted Day in a filled panel with a plus](images/property-chip-on-a-page-light.png)

<!-- code: PropPanelSample -->
```kotlin
PropPanel(onAdd = {}) {
    PropChip("Booked", icon = "mark-done", tint = palette.ok, onClick = {})
    PropChip("Lofoten", icon = "hexagon", onClick = {})
    PropChip("Day", icon = "calendar", set = false, onClick = {})
}
```
<!-- end -->

### Progress

A ring shows how far something is. Say it in words too.

![Rings that are empty, a quarter and wholly filled](images/property-chip-progress-light.png)

### Ring

`DoneRing` is the ring alone, beside a count of your own.

![A ring that is half filled](images/property-chip-ring-light.png)

## Do and don't

- Do put them in the same order everywhere.
- Do open a `Picker` from one in a panel.
- Don't repeat what the header of the group says.

## Accessibility

- The icon is not read out, so the text has to say enough.
- In a panel each chip has a touch area of 48dp. A theme with lower chips can set less between two lines with `touch` of its shape.

## API

### PropChip

One thing that is known of a row or a page, such as its project. In a `ListRow` it stands in `below` and only tells; in a `PropPanel` a tap changes it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | What is known, or the name of the property while it has no value. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `icon` | `String?` | `null` | The name of an icon before the text. |
| `tint` | `Color?` | `null` | The colour of the icon; null for the usual one. |
| `done` | `Float?` | `null` | A ring in place of the icon, filled as far as this part of 1. |
| `set` | `Boolean` | `true` | False while the property has no value, which shows it muted. |
| `onClick` | `(() -> Unit)?` | `null` | Opens the choice of another value; null for one that only tells. |

### PropPanel

What is known of the one thing a page shows, under its title: `PropChip`s that a tap changes, also those without a value yet.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onAdd` | `(() -> Unit)?` | `null` | Adds a button at the end for the properties that do not show. |
| `content` | `@Composable RowScope.() -> Unit` | required | The `PropChip`s, the most important first. |

### DoneRing

How far something is, as a small ring beside a count or a name.

| Name | Type | Default | What it does |
|---|---|---|---|
| `done` | `Float` | required | The part that is done, of 1. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
