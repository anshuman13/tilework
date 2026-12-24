---
title: Popover
group: Overlays
summary: A small card with a few lines, at the element it opens from.
names: [Popover]
related: [tooltip, menu, sheet]
since: 0.1.0
---

## When to use

- To explain a number or a word where it stands.
- For one or two small controls that belong to a button.

## When not to use

- For a list of actions, use a [menu](menu.md).
- For more than fits in the card, use a [sheet](sheet.md).
- For the name of an icon, use a [tooltip](tooltip.md).

## Example

Put it in one `Box` with the element it opens from.

![The button "8,420 steps" with a card that explains the number](images/popover-example-light.png)

<!-- code: PopoverSample -->
```kotlin
var open by remember { mutableStateOf(true) }
Box {
    Button("8,420 steps", onClick = { open = true })
    Popover(open, onDismiss = { open = false }) {
        Text("Counted by the phone in your pocket. Steps without it are missing.")
    }
}
```
<!-- end -->

## Variants

### With a control

For one or two small settings that belong to a button.

![The button View with a card that holds a switch](images/popover-with-a-control-light.png)

<!-- code: PopoverControlSample -->
```kotlin
var open by remember { mutableStateOf(true) }
var finished by remember { mutableStateOf(true) }
Box {
    Button("View", onClick = { open = true })
    Popover(open, onDismiss = { open = false }) {
        Switch(finished, { finished = it }, label = "Show finished")
    }
}
```
<!-- end -->

## Do and don't

- Do keep it to a few lines. It is 320dp wide at most.
- Don't put something in it that people need to finish a task.

## Accessibility

- It opens with a tap, so it works for everyone.
- Back and a tap outside close it.
- A long text wraps. The card scrolls when it is higher than the screen.

## API

### Popover

A small card at the element it opens from, for a few lines or controls; put both in one `Box`. For a list of actions use `Menu`, for more than fits in the card a `Sheet`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `expanded` | `Boolean` | required | Whether it is open. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |
