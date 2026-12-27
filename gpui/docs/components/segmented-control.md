---
title: Segmented control
group: Controls
summary: Switches between a few short choices, side by side.
names: [Choices::segments, Choice, kit::segmented, kit::seg_item]
also: [segmented button, toggle group, button group]
related: [tabs, radio-group, switch]
since: 0.1.0
---

## Example

![Day, Week and Month in one frame. Week is chosen](images/segmented-control-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Plan {
    range: usize,
}

impl Render for Plan {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Choices::segments("range", "Range", ["Day", "Week", "Month"], self.range).on_pick(cx.listener(
            |plan, at, _, cx| {
                plan.range = *at;
                cx.notify();
            },
        ))
    }
}
```
<!-- end -->

</details>

## States

### Disabled

Disable one part with `Choice::disabled`, or the whole control with its own `disabled`.

![A control whose Month is faded, beside one that is faded as a whole](images/segmented-control-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let part = [
    Choice::new("Day"),
    Choice::new("Week"),
    Choice::new("Month").disabled(true),
];
div()
    .flex()
    .flex_wrap()
    .justify_center()
    .gap(tokens::SPACE_16)
    .child(Choices::segments("part", "Range", part, 0))
    .child(Choices::segments("whole", "Range", ["Day", "Week", "Month"], 0).disabled(true))
```
<!-- end -->

</details>

## When to use

- To show the same thing in two to four ways

## When not to use

- For parts with different content, use [tabs](tabs.md).
- For choices that need explaining, use a [radio group](radio-group.md).
- For more than four choices, use a [select](select.md).

## Do and don't

- Do remember the choice.
- Do use words of about the same length.
- Don't let it wrap onto a second line.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the control. With `kit::seg_item` it stops at each part. |
| <kbd>←</kbd>, <kbd>→</kbd> | Chooses the part before or after. |
| <kbd>Home</kbd>, <kbd>End</kbd> | Chooses the first or the last. |

## Accessibility

The label is only read out, so choose words that are clear without it.

## API

<details>
<summary>API</summary>

<!-- api -->
### Choices

One of a few, as radio buttons, segments, tabs or pills. Tab reaches the group, and the arrow keys, Home and End choose in it.

| Name | What it does |
| --- | --- |
| `Choices::segments(id, label, items, at)` | A few short words side by side in a track, for how something is shown. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |

### Choice

One of `Choices`. A plain text is one too.

| Name | What it does |
| --- | --- |
| `Choice::new(label)` | A choice with this text. |
| `.disabled(disabled)` | Cannot be chosen now. The arrow keys step over it. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::segmented(items, c)` | A segmented control: a recessed track holding `seg_item`s. A screen reader finds a group and the place of each part. For a group with a name take `Choices::segments`. |
| `kit::seg_item(id, label, on, c)` | One choice of a `segmented` control; the caller handles the click. A label longer than the control is cut. Tab reaches it, and Enter or Space picks it. |
<!-- end -->

</details>
