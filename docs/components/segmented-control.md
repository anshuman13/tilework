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
- For a short choice in a form, under a `FieldLabel`.

## When not to use

- To switch between the views of a page, use [`Tabs`](tabs.md).
- For more than four choices, or long names, use a [`Select`](select.md) or a [`RadioGroup`](radio-group.md).
- For on and off, use a [`Switch`](switch.md).

## Example

<!-- code: SegmentedControlSample -->
```kotlin
var chosen by remember { mutableStateOf("week") }
SegmentedControl(
    items = listOf(Choice("day", "Day"), Choice("week", "Week"), Choice("month", "Month")),
    selected = chosen,
    onSelect = { chosen = it }
)
```
<!-- end -->

## Variants

![Controls with two, three and four choices](images/segmented-control-two-three-and-four-light.png)

All choices are equally wide. A long name wraps, and when a word does not fit the choices stand under each other.

## States

![A control that is off](images/segmented-control-off-light.png)

- One choice can be off by itself, with `enabled` of its `Choice`.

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
