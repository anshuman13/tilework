---
title: Tooltip
group: Over the page
summary: Names something the pointer or the keyboard is on.
names: [kit::Tip]
also: [hint, plain tooltip, title text]
related: [icon-button, hover-card, keyboard-hint]
since: 0.1.0
---

## Example

![A refresh button with the tooltip Get new prices](images/tooltip-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let refresh = kit::icon_button("refresh", "Get new prices", "refresh", &c).tip("Get new prices");
```
<!-- end -->

</details>

## Variants

Tab reaches a disabled `Button` or `IconButton` that has a `tip`.

![A faded Book button with a ring and the tooltip Choose the dates first](images/tooltip-reason-light.png)

<details>
<summary>Code</summary>

<!-- code: reason -->
```rust
let book = Button::new("book", "Book").disabled(true).tip("Choose the dates first");
```
<!-- end -->

</details>

## When to use

- To name an icon
- To say why a button is disabled

## When not to use

- A popover, for more than one line
- The `help` of a field, to explain it

## Do and don't

- Do write a few words.
- Don't repeat the text of the button.

## Accessibility

Tab shows it on anything the focus reaches, and Escape hides it. Give an icon a label too.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::Tip` | A tooltip, which `Hooks::tooltip_mark` can mark for tests. Give every icon button one. |
| `.tip(text)` | Shows this text while the pointer rests on the element, and while it has the focus from the keyboard. Escape, a press or leaving hides it. |
<!-- end -->

</details>
