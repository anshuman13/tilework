---
title: Radio group
group: Controls
summary: Shows a few choices under each other, to pick one.
names: [Choices::radio, Choice]
also: [radio button, option group, radio cards]
related: [select, segmented-control, checkbox]
since: 0.1.0
---

## Example

![Single, Double and Family under the label Room. Single is chosen](images/radio-group-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Room {
    size: usize,
}

impl Render for Room {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = Choices::radio("room", "Room", ["Single", "Double", "Family"], self.size).on_pick(cx.listener(
            |room, at, _, cx| {
                room.size = *at;
                cx.notify();
            },
        ));
        Field::new("Room", sizes)
    }
}
```
<!-- end -->

</details>

## Variants

### With help

When the names do not say enough, give each choice a muted line with `help`.

![Single and Double under the label Room, each with a muted line about the bed and the size](images/radio-group-help-light.png)

<details>
<summary>Code</summary>

<!-- code: help -->
```rust
let sizes = [
    Choice::new("Single").help("One bed, 14 m²"),
    Choice::new("Double").help("One wide bed, 20 m²"),
];
Field::new("Room", Choices::radio("beds", "Room", sizes, 0))
```
<!-- end -->

</details>

## States

### One disabled

Use `disabled` on a choice that cannot be picked now, and say why in its `help`.

![Under the label Room, Single is chosen, and Family is faded and sold out](images/radio-group-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let sizes = [
    Choice::new("Single"),
    Choice::new("Family").help("Sold out").disabled(true),
];
Field::new("Room", Choices::radio("left", "Room", sizes, 0))
```
<!-- end -->

</details>

## When to use

- To choose one of up to five that people compare

## When not to use

- For two to four short words, use a [segmented control](segmented-control.md).
- For more than about five choices, use a [select](select.md).
- To pick several, use [checkboxes](checkbox.md).

## Do and don't

- Do choose the most likely one from the start.
- Do say why a choice is disabled.
- Don't use it for yes or no. One checkbox is enough.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the chosen one, and then out of the group. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Chooses the one before or after, and passes a disabled one. |
| <kbd>Home</kbd>, <kbd>End</kbd> | Chooses the first or the last. |

## Accessibility

- The label of `radio` is only read out, so show one with `Field::new`.
- A screen reader can still find a disabled choice and its help.

## API

<details>
<summary>API</summary>

<!-- api -->
### Choices

One of a few, as radio buttons, segments, tabs or pills. Tab reaches the group, and the arrow keys, Home and End choose in it.

| Name | What it does |
| --- | --- |
| `Choices::radio(id, label, items, at)` | Radio buttons under each other. `label` is what a screen reader calls the group, and `at` the one that is chosen. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |

### Choice

One of `Choices`. A plain text is one too.

| Name | What it does |
| --- | --- |
| `Choice::new(label)` | A choice with this text. |
| `.help(text)` | A muted line under the text of a radio button. |
| `.disabled(disabled)` | Cannot be chosen now. The arrow keys step over it. |
<!-- end -->

</details>
