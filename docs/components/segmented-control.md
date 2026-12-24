---
title: Segmented control
group: Controls
summary: Switches between a few short choices, side by side.
names: [Choices::segments, kit::segmented, kit::seg_item]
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

- To show the same thing in two to five ways

## When not to use

- Tabs, for parts with different content
- A radio group, for choices that need explaining

## Do and don't

- Do remember the choice.
- Don't let it wrap.

## Keyboard

Tab reaches the control and the arrow keys choose. With `kit::seg_item`, Tab stops at each part.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Choices::segments(id, label, items, at)` | A few short words side by side in a track, for how something is shown. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |
| `kit::segmented(items, c)` | A segmented control: a recessed track holding `seg_item`s. A screen reader finds a group and the place of each part. For a group with a name take `Choices::segments`. |
| `kit::seg_item(id, label, on, c)` | One choice of a `segmented` control; the caller handles the click. A label longer than the control is cut. Tab reaches it, and Enter or Space picks it. |
<!-- end -->

</details>
