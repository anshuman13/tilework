---
title: Chip
group: Controls
summary: Turns a filter on or off with one click.
names: [kit::chip]
related: [checkbox, tag, segmented-control]
since: 0.1.0
---

## Example

![Direct is filled, With a bed and Refundable have a border](images/chip-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Search {
    on: [bool; 3],
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let chips = ["Direct", "With a bed", "Refundable"].into_iter().enumerate();
        let chips = chips.map(|(i, name)| {
            kit::chip(i, name, self.on[i], &c).on_click(cx.listener(move |search, _, _, cx| {
                search.on[i] = !search.on[i];
                cx.notify();
            }))
        });
        div().flex().gap(tokens::SPACE_8).children(chips)
    }
}
```
<!-- end -->

</details>

## When to use

- To narrow a list by things that can be on together

## When not to use

- A segmented control, if only one can be on
- A tag, for a property that cannot be clicked

## Do and don't

- Do place chips right over the list.
- Don't start an action with one.

## Keyboard

Tab does not reach it. Add `tab_index(0)` when there is no other way.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::chip(id, text, on, c)` | A filter chip: muted outline, filled when chosen. |
<!-- end -->

</details>
