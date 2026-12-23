---
title: Spinner
group: Marks and content
summary: Says that short work is going on.
names: [Spinner]
related: [progress, skeleton, button]
since: 0.1.0
---

## When to use

- For work of one to a few seconds, beside a word that says what it is.

## When not to use

- In a button, use its `loading`.
- For work that takes longer, use a progress bar.
- For a page or a list that loads, use a skeleton.

## Example

![A ring beside the text Looking for trains](images/spinner-example-light.png)

<!-- code: example -->
```rust
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(Spinner::new())
    .child(kit::meta("Looking for trains…", c.fg_muted))
```
<!-- end -->

## Variants

![Three rings of different sizes, the largest in the accent colour](images/spinner-sizes-light.png)

## Do and don't

- Do show it only after about 300 ms. A ring that flashes makes the app feel slower.
- Don't show more than one at a time.

## Accessibility

- A screen reader says "Loading", from `Strings::loading`.
- The ring stands still after `cx.set_reduce_motion(true)`. gpui does not read the setting of the system, so your app has to.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Spinner` | A turning ring for work that is short or whose length is unknown. It stands still after `cx.set_reduce_motion(true)`, which an app calls for people who want less motion. |
| `Spinner::new()` | A muted ring of the size of a button's icon. |
| `.color(color)` | Another colour of the theme. |
| `.size(size)` | Another size of the tokens. |
<!-- end -->
