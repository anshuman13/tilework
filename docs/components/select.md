---
title: Select
group: Input
summary: One pick out of a list that opens as a menu.
names: [Select]
related: [combobox, radio-group, segmented-control]
since: 0.1.0
---

## When to use

- In a form, for one pick out of about five to fifteen.

## When not to use

- For two to five choices that people should compare, use a [`RadioGroup`](radio-group.md).
- For a list that is long enough to search, use a [`Combobox`](combobox.md).
- For several picks, use a [`MultiCombobox`](combobox.md).
- For a list of actions, use a [`Menu`](menu.md).

## Example

<!-- code: SelectSample -->
```kotlin
var chosen by remember { mutableStateOf<String?>("garden") }
Select(
    items = listOf(Choice("home", "Home"), Choice("garden", "Garden"), Choice("trips", "Trips")),
    selected = chosen,
    onSelect = { chosen = it },
    label = "Notebook"
)
```
<!-- end -->

## States

![Selects with a value and a hint, without a value, with an error, and turned off](images/select-states-light.png)

- Without a value it says "Choose", or your own `placeholder`.

## Do and don't

- Do put the choices in an order people expect: by size, by date or by name.
- Do add a choice for "None" when it may stay empty.
- Don't use it for two choices. Two taps are more than one.
- Don't count on the `hint` of a `Choice`. The menu does not show it.

## Accessibility

- TalkBack reads the label, the chosen value and that it opens a list.
- The chosen item has a check mark in the menu, and is read as selected.
- A long value or choice wraps.

## API

### Select

One pick out of a list that opens as a menu; use `Combobox` when the list is long enough to search.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<Choice>` | required | The choices, in the order they show. |
| `selected` | `String?` | required | The `id` of the chosen one; null for none. |
| `onSelect` | `(String) -> Unit` | required | Gets the `id` of the choice that was tapped. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `LocalStrings.current.choose` | Muted text while it is empty. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
