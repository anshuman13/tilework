---
title: Changed elsewhere
group: Content
summary: Lets the user choose a version when a text was changed in two places.
names: [kit::changed]
also: [conflict, merge, sync]
related: [text-area, banner]
since: 0.1.0
---

## Example

![A Notes field, and under it Changed elsewhere with the other text and the buttons Keep mine and Use the other](images/changed-elsewhere-example-light.png)

<details>
<summary>Code</summary>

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

</details>

## When to use

- When a text the user is typing in was changed on another device

## When not to use

- When the user has not typed, show the new text at once.
- When both changes can be joined, join them.

## Do and don't

- Do keep what the user typed until they choose.
- Do keep the other text for a while.
- Don't choose for the user by which one is newer.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves from the field to the two buttons. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Chooses that text. |

## Accessibility

A screen reader says it when it appears.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::changed(other, mine, theirs, c)` | Under a field that was typed in while another device changed the same text: what the other wrote, and the choice, on a line of its own in a narrow page. Tab reaches the two buttons. |
<!-- end -->

</details>
