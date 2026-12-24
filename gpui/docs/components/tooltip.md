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

It shows under the pointer, and when the focus comes from the keyboard.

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

### Why it is disabled

Say in the `tip` of a disabled `Button` or `IconButton` what has to happen first. Tab then stops at it.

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

- For more than one line, use a [popover](popover.md).
- To explain a field, use the `help` of the [text field](text-field.md).

## Do and don't

- Do write a few words.
- Don't repeat the text of the button.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Shows it on anything the focus reaches. |
| <kbd>Escape</kbd> | Hides it. |

## Accessibility

Give an icon a label too. The tooltip is not its name.

## API

<details>
<summary>API</summary>

<!-- api -->
### kit::Tip

A tooltip, which `Hooks::tooltip_mark` can mark for tests. Give every icon button one.

| Name | What it does |
| --- | --- |
| `.tip(text)` | Shows this text while the pointer rests on the element, and while it has the focus from the keyboard. Escape, a press or leaving hides it. |
<!-- end -->

</details>
