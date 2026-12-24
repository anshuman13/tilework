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

### Sizes

It is as large as an icon. Set another `size` from the tokens for a small line or an empty page.

![Three rings from small to large, each with the name of its size](images/spinner-sizes-light.png)

<details>
<summary>Code</summary>

<!-- code: sizes -->
```rust
let spinners = [
    ("ICON_SMALL", tokens::ICON_SMALL),
    ("ICON", tokens::ICON),
    ("SPACE_24", tokens::SPACE_24),
];
let spinners = spinners.map(|(name, size)| {
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(Spinner::new().size(size))
        .child(name)
});
```
<!-- end -->

</details>

## When to use

- For work of a few seconds, beside a word

## When not to use

- In a button, use the `loading` of the [button](button.md).
- For longer work, use a [progress bar](progress.md).
- For a page that loads, use a [skeleton](skeleton.md).

## Do and don't

- Do show it only after about 300 ms.
- Don't show more than one at a time.

## Accessibility

- Put a word beside it. The ring alone does not say what is going on.
- It doesn't move when the system asks for less motion.

## API

<details>
<summary>API</summary>

<!-- api -->
### Spinner

A turning ring for work that is short or whose length is unknown. It does not move when the system asks for less motion.

| Name | What it does |
| --- | --- |
| `Spinner::new()` | A muted ring of the size of a button's icon. |
| `.color(color)` | Another colour of the theme. |
| `.size(size)` | Another size of the tokens. |
<!-- end -->

</details>
