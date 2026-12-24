---
title: Segmented control
group: Input
summary: Two to four short choices side by side.
names: [SegmentedControl]
related: [tabs, radio-group, chip]
since: 0.1.0
---

## When to use

- To change how the same thing shows: list or board, day or week.
- For a short choice in a form, with its name above it.

## When not to use

- To switch between the views of a page, use [tabs](tabs.md).
- For more than four choices, or long names, use a [select](select.md) or a [radio group](radio-group.md).
- For on and off, use a [switch](switch.md).

## Example

![Day, Week and Month with Week chosen](images/segmented-control-example-light.png)

<!-- code: SegmentedControlSample -->
```kotlin
val spans = listOf(Choice("day", "Day"), Choice("week", "Week"), Choice("month", "Month"))
var chosen by remember { mutableStateOf("week") }
SegmentedControl(spans, selected = chosen, onSelect = { chosen = it })
```
<!-- end -->

## Variants

### Two to four

All choices are equally wide. A long name wraps, and when a word does not fit the choices stand under each other.

![Controls with two, three and four choices](images/segmented-control-two-three-and-four-light.png)

### In a form

It has no label of its own. Put a `FieldLabel` above it.

![The label Repeat above "Every week" and "Every month"](images/segmented-control-in-a-form-light.png)

<!-- code: FieldLabelSample -->
```kotlin
var repeat by remember { mutableStateOf("week") }
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
    FieldLabel("Repeat")
    SegmentedControl(
        items = listOf(Choice("week", "Every week"), Choice("month", "Every month")),
        selected = repeat,
        onSelect = { repeat = it }
    )
}
```
<!-- end -->

## States

The whole control is off here. One choice can be off by itself, with `enabled` of its `Choice`.

![A control that is off](images/segmented-control-off-light.png)

## Do and don't

- Do keep each name to one word.
- Do always have one chosen.
- Don't use it for actions. Put buttons in a [`ButtonRow`](button.md).

## Accessibility

- TalkBack reads each choice as a radio button in a group, and says which one is chosen.
- The chosen one has heavier text as well as a fill, so it does not depend on colour alone.
- With a large text size the choices go under each other, so no word is cut.

## API

### SegmentedControl

Two to four short picks side by side that change what shows below; use `Tabs` for the views of a page.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<Choice>` | required | Two to four choices. |
| `selected` | `String?` | required | The `id` of the chosen one; null for none. |
| `onSelect` | `(String) -> Unit` | required | Gets the `id` of the choice that was tapped. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
