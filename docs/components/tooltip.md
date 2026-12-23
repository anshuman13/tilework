---
title: Tooltip
group: Over the page
summary: Names something while the pointer rests on it.
names: [kit::Tip]
related: [icon-button, hover-card, keyboard-hint]
since: 0.1.0
---

## When to use

- To name an icon. `IconButton` does this itself.
- To say why a button is disabled.
- To show a text that is cut. `kit::cut` does this itself.

## When not to use

- For more than one line, use a popover.
- For help at a field, use its `help`.

## Example

![A refresh button with the tooltip Get new prices](images/tooltip-example-light.png)

<!-- code: example -->
```rust
let refresh = kit::icon_button("refresh", "Get new prices", "refresh", &c).tip("Get new prices");
```
<!-- end -->

## Variants

`Button` has a `tip`, which also shows while it is disabled.

![A faded Book button with the tooltip Choose the dates first](images/tooltip-reason-light.png)

<!-- code: reason -->
```rust
let book = Button::new("book", "Book").disabled(true).tip("Choose the dates first");
```
<!-- end -->

## Do and don't

- Do write a few words.
- Don't repeat the text of the button.

## Accessibility

- The keyboard and a screen reader do not reach it. Give a label too.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::Tip` | A tooltip, which `Hooks::tooltip_mark` can mark for tests. Give every icon button one. |
| `.tip(text)` | Shows this text while the pointer rests on the element. |
<!-- end -->
