---
title: Picker
group: Overlays
summary: Picks the value of one property in a card over the page.
names: [Picker, PickItem]
related: [property-chip, select, menu]
since: 0.4.0
---

## When to use

- To change one thing of a row or page at once, such as its state.

## When not to use

- For a field in a form, use a [select](select.md) or [combobox](combobox.md).
- For actions, use a [menu](menu.md).

## Example

![A card called State with three values. Booked has a tick](images/picker-example-light.png)

<!-- code: PickerSample -->
```kotlin
var state by remember { mutableStateOf("booked") }
var open by remember { mutableStateOf(false) }
val states = listOf(
    PickItem("planned", "Planned", "mark-empty"),
    PickItem("started", "Started", "mark-half", palette.warn),
    PickItem("booked", "Booked", "mark-done", palette.ok)
)
PropChip(states.first { it.id == state }.label, onClick = { open = true })
if (open) {
    Picker("State", states, setOf(state), onPick = {
        state = it
        open = false
    }, onDismiss = { open = false })
}
```
<!-- end -->

## Variants

### Several with a search field

With `several`, the card stays after a tap. Set `search` when the list does not fit.

![Four trips with check boxes under a search field, two of them ticked](images/picker-several-with-a-search-field-light.png)

## Do and don't

- Do give all values an icon, or none.
- Do save at once, without a button.
- Don't open a picker from a picker.

## Accessibility

- TalkBack says which value is chosen.
- Back and a tap beside the card close it without a change.

## API

### Picker

Picks the value of one property, such as a state or a project, in a card over the page. A tap picks, and the page shows it at once. For a field in a form use `Select` or `Combobox`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name of the property. |
| `items` | `List<PickItem>` | required | The values, in the order they show. |
| `selected` | `Set<String>` | required | The `id`s of the values it has now. |
| `onPick` | `(String) -> Unit` | required | Gets the `id` of the value that was tapped. Close the picker here, unless it can have `several`. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed without a pick. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `several` | `Boolean` | `false` | Several can be on together: a tap turns one on or off, and the card stays. |
| `search` | `Boolean` | `false` | Puts a search field over the values, for a list that does not fit on the screen. |

### PickItem

One value of a `Picker`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What `onPick` gets when this is tapped. |
| `label` | `String` | required | The name that shows. |
| `icon` | `String?` | `null` | The name of an icon before it. |
| `tint` | `Color?` | `null` | The colour of the icon, such as that of a state. |
| `hint` | `String?` | `null` | A muted line under the name. |
| `heading` | `String?` | `null` | A heading over it, for a list of unlike things. |
