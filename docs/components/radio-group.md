---
title: Radio group
group: Controls
summary: One pick out of a few that all stay in view.
names: [RadioGroup, ChoiceRow, Choice]
related: [select, segmented-control, checkbox]
since: 0.1.0
---

## When to use

- For one pick out of two to five, when people should see all of them before they choose.
- When the choices need a second line to explain them.
- Use `ChoiceRow` for the same thing in a list that fills a page or a sheet.

## When not to use

- For more than about five choices, use a [`Select`](select.md).
- For two to four short words that change what shows below, use a [`SegmentedControl`](segmented-control.md).
- For yes or no, use a [`Checkbox`](checkbox.md) or a [`Switch`](switch.md).

## Example

<!-- code: RadioGroupSample -->
```kotlin
var chosen by remember { mutableStateOf("week") }
RadioGroup(
    items = listOf(Choice("day", "Every day"), Choice("week", "Every week", hint = "On Mondays")),
    selected = chosen,
    onSelect = { chosen = it },
    label = "Water the plants"
)
```
<!-- end -->

## Variants

![A list of languages with a check mark at the chosen one](images/radio-group-in-a-list-light.png)

A `ChoiceRow` marks the chosen one with a check at the end.

<!-- code: ChoiceRowSample -->
```kotlin
var chosen by remember { mutableStateOf("Name") }
Group {
    ChoiceRow("Name", checked = chosen == "Name", onClick = { chosen = "Name" })
    Hairline()
    ChoiceRow("Date", checked = chosen == "Date", onClick = { chosen = "Date" })
}
```
<!-- end -->

## States

![A group with a label and a hint, with Medium chosen](images/radio-group-with-a-label-light.png)

![A group with nothing chosen and an error below it](images/radio-group-with-an-error-light.png)

![A group with one choice off, and a group that is off as a whole](images/radio-group-one-off-all-off-light.png)

## Do and don't

- Do choose the most common one from the start, unless the choice has to be made on purpose.
- Do put them in an order people expect, such as small to large.
- Don't let a tap save and close a page at once, when people may want to compare.

## Accessibility

- TalkBack reads each choice as a radio button and says which one is chosen.
- A `ChoiceRow` says "Selected" at the chosen one. The word is `selected` in `Strings`.

## API

### RadioGroup

One pick out of a few that all stay in view; use `Select` for more than about five.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<Choice>` | required | The choices, in the order they show. |
| `selected` | `String?` | required | The `id` of the chosen one; null for none. |
| `onSelect` | `(String) -> Unit` | required | Gets the `id` of the choice that was tapped. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `label` | `String?` | `null` | The name above or beside it, which TalkBack reads. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### ChoiceRow

One of several choices in a list, with a check mark when it is the chosen one.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `CharSequence` | required | The choice. |
| `meta` | `CharSequence?` | `null` | A muted line under it. |
| `checked` | `Boolean` | required | Whether it is the chosen one. |
| `onClick` | `(() -> Unit)?` | required | Runs after a tap; null when it cannot be picked. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Choice

One pick in a `RadioGroup`, `SegmentedControl`, `Select` or `Combobox`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What `onSelect` gets when this is picked. |
| `label` | `String` | required | The name that shows. |
| `hint` | `String?` | `null` | A second line; only where the choices are a list. |
| `enabled` | `Boolean` | `true` | Whether it can be picked. |
| `id` | `String,` | `none` | What `onSelect` gets when this is picked. |
| `label` | `String,` | `none` | The name that shows. |
| `hint` | `String? = null,` | `none` | A second line; only where the choices are a list. |
| `enabled` | `Boolean = true` | `none` | Whether it can be picked. |
