---
title: Popover
group: Over the page
summary: Shows more details beside a button when it is clicked.
names: [popover]
also: [overlay, popup, rich tooltip]
related: [tooltip, hover-card, menu, sheet]
since: 0.1.0
---

## Example

![A button that says 4,200 in all, with an open card under it that lists train, hotel and museum](images/popover-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let price = popover("price", Button::new("why", "4,200 in all"), |_, cx| {
    let c = Theme::of(cx).c;
    div()
        .w(px(220.))
        .child(facts([("Train", "1,400"), ("Hotel", "2,500"), ("Museum", "300")], &c))
});
```
<!-- end -->

</details>

## When to use

- For details or a few settings of one button

## When not to use

- A tooltip, for one short text
- A menu, for actions
- A dialog, for a form

## Do and don't

- Do keep it small.
- Don't open a popover from a popover.

## Keyboard

Enter opens it and Escape closes it.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `popover(id, trigger, content)` | Content that opens at a button and stays until a click beside it or Escape. What it returns is gpui-kit's builder, for its `anchor`, `open` and `on_open_change`. |
<!-- end -->

</details>
