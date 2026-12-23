---
title: Popover
group: Over the page
summary: Shows a little more at a click, beside the button.
names: [popover]
related: [tooltip, hover-card, menu, sheet]
since: 0.1.0
---

## When to use

- For details or a few settings that belong to one button.

## When not to use

- For one short text, use a tooltip.
- For a list of actions, use a menu.
- For a form that must be finished, use a dialog.

## Example

![A button that says 4,200 in all, with an open card under it that lists train, hotel and museum](images/popover-example-light.png)

What `popover` returns is gpui-kit's builder, so you can change its `anchor` or keep `open` yourself.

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

- Do keep it small enough to read at a glance.
- Do let the button say what is behind it.
- Don't open a popover from a popover.

## Accessibility

- Enter on the button opens it. Escape closes it.
- A click beside it closes it too.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `popover(id, trigger, content)` | Content that opens at a button and stays until a click beside it or Escape. What it returns is gpui-kit's builder, for its `anchor`, `open` and `on_open_change`. |
<!-- end -->
