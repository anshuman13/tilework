---
title: Radio group
group: Controls
summary: Shows a few choices under each other, of which one is taken.
names: [Choices::radio, Choice]
related: [select, segmented-control, checkbox]
since: 0.1.0
---

## When to use

- To choose one of up to six that people compare.
- When each needs a line of explanation.

## When not to use

- For a few short words, use a segmented control.
- For a longer list, use a select.
- To pick several, use checkboxes.

## Example

![A group called Room with Single chosen, Double, and Family, which is faded and sold out](images/radio-group-example-light.png)

`Field::new` puts a visible label over it. The label of `radio` is for the screen reader.

<!-- code: example -->
```rust
struct Room {
    size: usize,
}

impl Render for Room {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = [
            Choice::new("Single").help("One bed, 14 m²"),
            Choice::new("Double").help("One wide bed, 20 m²"),
            Choice::new("Family").help("Sold out").disabled(true),
        ];
        let radio = Choices::radio("room", "Room", sizes, self.size).on_pick(cx.listener(|room, at, _, cx| {
            room.size = *at;
            cx.notify();
        }));
        Field::new("Room", radio)
    }
}
```
<!-- end -->

## States

![A faded group with Single and Double](images/radio-group-disabled-light.png)

One choice can be disabled too. Say why in its `help`.

## Do and don't

- Do choose the most likely one from the start.
- Do put them in an order people expect.

## Accessibility

- Tab reaches the group. The arrow keys choose.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Choices::radio(id, label, items, at)` | Radio buttons under each other. `label` is what a screen reader calls the group, and `at` the one that is chosen. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |
| `Choice` | One of `Choices`. A plain text is one too. |
| `Choice::new(label)` | A choice with this text. |
| `.help(text)` | A muted line under the text of a radio button. |
| `.count(n)` | How many things a tab holds. |
| `.disabled(disabled)` | Cannot be chosen now. The arrow keys step over it. |
<!-- end -->
