---
title: Changed elsewhere
group: Content
summary: Lets the user choose a version when a text was changed in two places.
names: [kit::changed, kit::versions]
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

## Variants

### Both texts

For a longer text, `kit::versions` shows both and marks the words that differ.

![Two texts beside each other. After lunch is marked in one and before noon in the other](images/changed-elsewhere-both-light.png)

<details>
<summary>Code</summary>

<!-- code: both -->
```rust
let here = ("Here, now", "Call the hotel after lunch");
let there = ("On the phone, 14:02", "Call the hotel before noon");
let buttons = div()
    .flex()
    .justify_end()
    .gap(tokens::SPACE_8)
    .child(Button::new("there", "Use the phone's"))
    .child(Button::new("here", "Keep this").primary());
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(kit::versions(here, there, &c))
    .child(buttons)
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
| `kit::versions(one, other, c)` | Two versions of a text beside each other, below each other in a narrow page, with the words that differ marked. Each has a line over it that says where it is from. For a text that was changed in two places, put the choice under it. |
<!-- end -->

</details>
