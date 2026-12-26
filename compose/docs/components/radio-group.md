---
title: Radio group
group: Input
summary: One pick out of a few that all stay in view.
names: [RadioGroup, ChoiceRow, Choice, RadioMark]
related: [select, segmented-control, checkbox]
since: 0.1.0
---

## When to use

- For one pick out of two to five, when people should see all of them before they choose.
- When the choices need a second line to explain them.
- Use `ChoiceRow` for the same thing in a list that fills a page or a sheet.

## When not to use

- For more than about five choices, use a [select](select.md).
- For two to four short words that change what shows below, use a [segmented control](segmented-control.md).
- For yes or no, use a [checkbox](checkbox.md) or a [switch](switch.md).

## Example

![Water the plants: every day, every week or never, with every week chosen](images/radio-group-example-light.png)

<!-- code: RadioGroupSample -->
```kotlin
var chosen by remember { mutableStateOf("week") }
RadioGroup(
    items = listOf(
        Choice("day", "Every day"),
        Choice("week", "Every week", hint = "On Mondays"),
        Choice("never", "Never")
    ),
    selected = chosen,
    onSelect = { chosen = it },
    label = "Water the plants"
)
```
<!-- end -->

## Variants

### In a list

For a page or a sheet that is all choices. A `ChoiceRow` marks the chosen one with a check at the end.

![Name, Date and Size with a check mark at Name](images/radio-group-in-a-list-light.png)

<!-- code: ChoiceRowSample -->
```kotlin
var chosen by remember { mutableStateOf("Name") }
Group {
    ChoiceRow("Name", checked = chosen == "Name", onClick = { chosen = "Name" })
    Hairline()
    ChoiceRow("Date", checked = chosen == "Date", onClick = { chosen = "Date" })
    Hairline()
    ChoiceRow("Size", checked = chosen == "Size", onClick = { chosen = "Size" })
}
```
<!-- end -->

### In rows with more text

Only the circle, for a row that takes the tap. Use a `RadioMark`.

![Fast train chosen, and Night train](images/radio-group-in-rows-with-more-text-light.png)

<!-- code: RadioMarkSample -->
```kotlin
var fast by remember { mutableStateOf(true) }
Column {
    ListRow("Fast train", "2 h 10 min", leading = { RadioMark(fast) }, onClick = { fast = true })
    ListRow("Night train", "7 h", leading = { RadioMark(!fast) }, onClick = { fast = false })
}
```
<!-- end -->

## States

### Error

Nothing is chosen at first when the choice has to be made on purpose. Pass null as `selected`, and an `error` when people go on without one.

![Three sizes with none chosen and "Pick a size" below](images/radio-group-with-an-error-light.png)

### Off

Turn off one choice with `enabled` of its `Choice`, and say why in its hint. The second group is off as a whole.

![Post chosen and Courier off, and a group of two that is off](images/radio-group-one-off-all-off-light.png)

## Do and don't

- Do choose the most common one from the start, unless the choice has to be made on purpose.
- Do put them in an order people expect, such as small to large.
- Do add a choice such as "No reminder" when people may want none. A pick cannot be taken back.
- Don't let a tap save and close a page at once, when people may want to compare.

## Accessibility

- TalkBack reads each choice as a radio button and says which one is chosen.
- A `ChoiceRow` says "Selected" at the chosen one. The word is `selected` in `Strings`.
- A long choice wraps, and the circle stays beside its first line.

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
| `leading` | `(@Composable () -> Unit)?` | `null` | Stands before the text, such as an icon. |

### Choice

One pick in a `RadioGroup`, `SegmentedControl`, `Select` or `Combobox`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What `onSelect` gets when this is picked. |
| `label` | `String` | required | The name that shows. |
| `hint` | `String?` | `null` | A second line; only where the choices are a list. |
| `enabled` | `Boolean` | `true` | Whether it can be picked. |

### RadioMark

Only the circle of a choice in a `RadioGroup`, for a row of your own that takes the tap.

| Name | Type | Default | What it does |
|---|---|---|---|
| `on` | `Boolean` | required | Whether it is the chosen one. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
