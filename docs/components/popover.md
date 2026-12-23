---
title: Popover
group: Over the page
summary: Shows more details beside a button when it is clicked.
names: [popover]
related: [tooltip, hover-card, menu, sheet]
since: 0.1.0
---

## When to use

- For details or a few settings of one button.

## When not to use

- For one short text, use a tooltip.
- For actions, use a menu.
- For a form, use a dialog.

## Example

![A button that says 4,200 in all, with an open card under it that lists train, hotel and museum](images/popover-example-light.png)

It returns gpui-kit's builder, so you can change its `anchor` or keep `open` yourself.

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

## Do and don't

- Do keep it small.
- Don't open a popover from a popover.

## Accessibility

- Enter opens it. Escape or a click beside it closes it.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `popover(id, trigger, content)` | Content that opens at a button and stays until a click beside it or Escape. What it returns is gpui-kit's builder, for its `anchor`, `open` and `on_open_change`. |
<!-- end -->
