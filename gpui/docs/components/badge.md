---
title: Badge
group: Content
summary: Shows how many there are, or that there is something new.
names: [Badge]
also: [counter label, notification badge, dot, count]
related: [tag, tabs, list-row]
since: 0.1.0
---

## Example

![Messages with a 3 at the right](images/badge-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let row = kit::row("messages", &c)
    .child(kit::lines("Messages", None, &c))
    .child(Badge::count(3));
```
<!-- end -->

</details>

## Variants

Above 99 it says "99+".

![A 3 in grey, a 3 in blue and 99+ in red](images/badge-tones-light.png)

<details>
<summary>Code</summary>

<!-- code: tones -->
```rust
let badges = [
    Badge::count(3),
    Badge::count(3).tone(Tone::Info),
    Badge::count(120).tone(Tone::Err),
];
```
<!-- end -->

</details>

![Offers with a dot at the right](images/badge-dot-light.png)

<details>
<summary>Code</summary>

<!-- code: dot -->
```rust
let row = kit::row("offers", &c)
    .child(kit::lines("Offers", None, &c))
    .child(Badge::dot("New"));
```
<!-- end -->

</details>

## When to use

- For a number that needs attention, such as unread messages
- A dot, when the number does not matter

## When not to use

- A tag, for a state in words
- Muted text, for plain information

## Do and don't

- Do take it away once the user has seen the thing.
- Don't put badges on everything.

## Accessibility

Say in the row what is counted, and label a dot, such as "New".

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Badge` | How many of something, or a dot that says there is something new. |
| `Badge::count(n)` | A number, written "99+" above 99. |
| `Badge::dot(label)` | A dot. `label` is what a screen reader says, such as "Unread". |
| `.tone(tone)` | What it is about, which gives its colour. |
<!-- end -->

</details>
