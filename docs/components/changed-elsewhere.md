---
title: Changed elsewhere
group: Marks and content
summary: Lets the user choose a version when a text was changed in two places.
names: [kit::changed]
related: [text-area, banner]
since: 0.1.0
---

## When to use

- When a text the user is typing in was changed on another device.

## When not to use

- When the user has not typed, show the new text at once.
- When both changes can be kept, join them.

## Example

![A Notes field, and under it Changed elsewhere with the other text and the buttons Keep mine and Use the other](images/changed-elsewhere-example-light.png)

It shows the first line of the other text, or "Cleared elsewhere".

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

- Do keep what the user typed until they choose.
- Do keep the other text for a while.

## Accessibility

- Tab does not reach the two buttons. Add `tab_index(0)` to them.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::changed(other, mine, theirs, c)` | Under a field that was typed in while another device changed the same text: what the other wrote, and the choice. |
<!-- end -->
