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

### Tones

Grey is for a plain count, blue for something new and red for what went wrong. Above 99 it says "99+".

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

### Dot

When the number does not matter, `Badge::dot` only says that there is something new.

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

## When not to use

- For a state in words, use a [tag](tag.md).
- For a plain number in a row, use the `kit::meta` of a [list row](list-row.md).

## Do and don't

- Do take it away once the user has seen the thing.
- Don't show a badge that says 0.

## Accessibility

Say in the row what is counted, and label a dot, such as "New".

## API

<details>
<summary>API</summary>

<!-- api -->
### Badge

How many of something, or a dot that says there is something new.

| Name | What it does |
| --- | --- |
| `Badge::count(n)` | A number, written "99+" above 99. |
| `Badge::dot(label)` | A dot. `label` is what a screen reader says, such as "Unread". |
| `.tone(tone)` | What it is about, which gives its colour. |
<!-- end -->

</details>
