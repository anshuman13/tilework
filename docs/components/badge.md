---
title: Badge
group: Marks and content
summary: Shows how many there are, or that there is something new.
names: [Badge]
related: [tag, tabs, list-row]
since: 0.1.0
---

## When to use

- For a number that asks for attention, such as unread messages.
- `Badge::dot` when the number does not matter.

## When not to use

- For a state in words, use a pill, which is on the page of the tag.
- For a number that is only information, use plain muted text.

## Example

![Messages with a 3 and Offers with a dot](images/badge-example-light.png)

<!-- code: example -->
```rust
let rows = vec![
    kit::row("messages", &c)
        .child(kit::lines("Messages", None, &c))
        .child(Badge::count(3))
        .into_any_element(),
    kit::row("offers", &c)
        .child(kit::lines("Offers", None, &c))
        .child(Badge::dot("New"))
        .into_any_element(),
];
kit::list(rows, kit::ROW_PAD, &c)
```
<!-- end -->

## Variants

![Counts in grey, blue and red, and three dots in different colours](images/badge-tones-light.png)

Above 99 it says "99+".

## Do and don't

- Do take it away as soon as the user has seen the thing.
- Do leave it out when the count is 0.
- Don't put badges on everything. Then none of them stands out.

## Accessibility

- A dot has a label for the screen reader, such as "New".
- A count is only a number. Say in the row what is counted.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Badge` | How many of something, or a dot that says there is something new. |
| `Badge::count(n)` | A number, written "99+" above 99. |
| `Badge::dot(label)` | A dot. `label` is what a screen reader says, such as "Unread". |
| `.tone(tone)` | What it is about, which gives its colour. |
<!-- end -->
