---
title: Spinner
group: Content
summary: Shows that something short is in progress.
names: [Spinner]
also: [loader, loading, circular progress, activity indicator]
related: [progress, skeleton, button]
since: 0.1.0
---

## Example

![A ring beside the text Looking for trains](images/spinner-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(Spinner::new())
    .child(div().text_color(c.fg_muted).child("Looking for trains…"))
```
<!-- end -->

</details>

## Variants

![Three rings of different sizes](images/spinner-sizes-light.png)

<details>
<summary>Code</summary>

<!-- code: sizes -->
```rust
let spinners = [
    Spinner::new().size(tokens::ICON_SMALL),
    Spinner::new(),
    Spinner::new().size(tokens::SPACE_24),
];
```
<!-- end -->

</details>

## When to use

- For work of a few seconds, beside a word

## When not to use

- `loading`, in a button
- A progress bar, for longer work
- A skeleton, for a page that loads

## Do and don't

- Do show it only after about 300 ms.
- Don't show more than one at a time.

## Accessibility

It doesn't move after `cx.set_reduce_motion(true)`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Spinner` | A turning ring for work that is short or whose length is unknown. It does not move after `cx.set_reduce_motion(true)`, which an app calls for people who want less motion. |
| `Spinner::new()` | A muted ring of the size of a button's icon. |
| `.color(color)` | Another colour of the theme. |
| `.size(size)` | Another size of the tokens. |
<!-- end -->

</details>
