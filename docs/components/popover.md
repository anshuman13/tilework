---
title: Popover
group: Over the page
summary: Shows more details beside a button when it is clicked.
names: [popover, Popover]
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

- Enter or Space opens it, and the focus goes into it.
- Tab and Shift Tab stay in it, and scroll a long one.
- Escape closes it, and the focus goes back to the button.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `popover(id, trigger, content)` | Content that opens at a button and stays until Escape, a click beside it or another press of the button. The focus goes into it, Tab stays in it, and the focus goes back when it closes. It scrolls when it is higher than the window. |
| `Popover` | What `popover` returns. Its style is that of the card. |
| `.label(label)` | What a screen reader calls it. Without this it has the name of its `Button` or `IconButton`; give one to a popover at any other button. |
| `.anchor(anchor)` | The corner of the card that stands at the button. At first it is the top left, so the card opens under the button. |
| `.open(open)` | Opens and closes it from the app, such as from a button inside it. Keep the value up to date with `on_open_change`. |
| `.on_open_change(change)` | Runs when the user opens or closes it, with whether it is open now. |
<!-- end -->

</details>
