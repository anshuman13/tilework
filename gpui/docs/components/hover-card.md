---
title: Hover card
group: Over the page
summary: Shows more about a person or thing while the pointer rests on it.
names: [hover_card]
also: [preview card, popup]
related: [tooltip, popover, avatar]
since: 0.1.0
---

## Example

![A pill with Kim Berg, and under it a card with an avatar and On 3 of your trips](images/hover-card-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let who = hover_card("kim", kit::pill("Kim Berg", c.hue_blue), move |_, _| {
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(Avatar::new("Kim Berg"))
        .child(kit::lines("Kim Berg", Some("On 3 of your trips".into()), &c))
});
```
<!-- end -->

</details>

## When to use

- For a preview of what a click opens, such as a person

## When not to use

- For a word or two, use a [tooltip](tooltip.md).
- For anything the user must know or do, use a [popover](popover.md).

## Do and don't

- Do show the same facts on the page it opens.
- Don't put buttons or links in it.

## Accessibility

The keyboard and a screen reader do not reach it.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `hover_card(id, trigger, content)` | More about something while the pointer rests on it. Say nothing here that is not said elsewhere: the keyboard does not reach it. It scrolls when it is higher than the window. |
<!-- end -->

</details>
