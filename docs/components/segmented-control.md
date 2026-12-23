---
title: Segmented control
group: Controls
summary: Switches between a few short choices that stand side by side.
names: [Choices::segments, kit::segmented, kit::seg_item]
related: [tabs, radio-group, switch]
since: 0.1.0
---

## When to use

- To change how the same thing is shown, such as by day or week.
- For two to five choices of one word.

## When not to use

- For parts with different content, use tabs.
- For choices that need explaining, use a radio group.
- For many, use a select.

## Example

![Day, Week and Month in one frame. Week is chosen](images/segmented-control-example-light.png)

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

`kit::segmented` and `kit::seg_item` are the frame and its parts. Tab then stops at each part.

## States

![A control whose Month is faded, beside one that is faded as a whole](images/segmented-control-states-light.png)

## Do and don't

- Do remember the choice.
- Don't let it wrap.

## Accessibility

- Tab reaches the control. The arrow keys choose.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Choices::segments(id, label, items, at)` | A few short words side by side in a track, for how something is shown. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |
| `kit::segmented(items, c)` | A segmented control: a recessed track holding `seg_item`s. |
| `kit::seg_item(id, label, on, c)` | One choice of a `segmented` control; the caller handles the click. Tab reaches it, and Enter or Space picks it. |
<!-- end -->
