---
title: Changed elsewhere
group: Marks and content
summary: Lets the user choose when a text was changed in two places.
names: [kit::changed]
related: [text-area, banner]
since: 0.1.0
---

## When to use

- Under a field that is being typed in, when the same text was changed on another device.

## When not to use

- When the user has not typed anything, show the new text at once.
- When both changes can be kept, join them.

## Example

![A Notes field, and under it Changed elsewhere with the other text and the buttons Keep mine and Use the other](images/changed-elsewhere-example-light.png)

It shows the first line of the other text. When the other text is empty it says "Cleared elsewhere".

<!-- code: example -->
```rust
let mine = kit::button("mine", "Keep mine", &c).on_click(|_, _, _| println!("mine"));
let other = kit::button("other", "Use the other", &c).on_click(|_, _, _| println!("the other"));
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_4)
    .child(Field::area("Notes", &notes))
    .child(kit::changed("Call the hotel before noon", mine, other, &c))
```
<!-- end -->

## Do and don't

- Do leave what the user typed in the field until they choose.
- Do keep the text that was not chosen for a while, so it can be brought back.

## Accessibility

- Tab does not reach the two buttons, since they are made with `kit::button`. Add `tab_index(0)` to them.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::changed(other, mine, theirs, c)` | Under a field that was typed in while another device changed the same text: what the other wrote, and the choice. |
<!-- end -->
