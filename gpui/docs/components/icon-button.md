---
title: Icon button
group: Controls
summary: Starts an action with an icon people know, and names it in a tooltip.
names: [IconButton, kit::icon_button, kit::icon_button_off, kit::hover_button]
also: [toggle button, action button]
related: [button, tooltip, menu]
since: 0.1.0
---

## Example

![A Search button with the tooltip Search under it](images/icon-button-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
IconButton::new("search", "Search", "search")
    .on_click(|_, _, _| println!("search"))
```
<!-- end -->

</details>

## Variants

### In a row

To keep a list calm, `kit::hover_button` shows its button only under the pointer or with the focus.

![The row Oslo with the pointer on it, which shows an Archive button beside Edit](images/icon-button-in-rows-light.png)

<details>
<summary>Code</summary>

<!-- code: in-rows -->
```rust
let row = kit::row("oslo", &c)
    .aria_label("Oslo")
    .child(kit::lines("Oslo", None, &c))
    .child(kit::hover_button("archive", "Archive", "archive", &c).tip("Archive"))
    .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"));
kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## States

### Plain, on and off

Set `on` for something that stays on, such as a pin, and `disabled` for what cannot be pressed now.

![A plain Pin button, one that is on with a violet fill, and a faded one](images/icon-button-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_4)
    .child(IconButton::new("plain", "Pin", "pinned"))
    .child(IconButton::new("on", "Pin", "pinned").on(true))
    .child(IconButton::new("off", "Pin", "pinned").disabled(true))
```
<!-- end -->

</details>

## When to use

- For an icon people know, such as Search
- For something on or off, such as Pin

## When not to use

- When the icon needs explaining, use a [button](button.md) with text.
- For more than three in a row, put the rest in a [menu](menu.md).

## Do and don't

- Do name the action, such as "Copy link".
- Do use one icon for one action in the whole app.
- Don't let `hover_button` be the only way to do something.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the button and shows its tooltip. It passes a disabled one without a `tip`. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses it. |

## Accessibility

The label is what a screen reader reads, and what the tooltip says unless you give it a `tip`.

## API

<details>
<summary>API</summary>

<!-- api -->
### IconButton

A button with only an icon. Its label is what a screen reader says, and the tooltip unless it has a `tip`.

| Name | What it does |
| --- | --- |
| `IconButton::new(id, label, icon)` | A button that shows the codicon `icon`. |
| `.on(on)` | Makes it a toggle, filled while it is on. |
| `.round()` | A circle with a line around it, beside round tabs and buttons. |
| `.tip(text)` | Text in the tooltip in place of the label. Tab reaches a disabled button that has one, so say there why it is disabled. |
| `.disabled(disabled)` | Cannot be pressed now. Tab passes it, unless it has a `tip`. If it has the focus by then, it keeps it. |
| `.on_click(click)` | What a press does. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::icon_button(id, label, icon_name, c)` | An icon button. `label` is what a screen reader says; show it with `tip` too. Tab reaches it, and Enter or Space presses it. |
| `kit::icon_button_off(id, label, icon_name, c)` | The icon button while it cannot be used. Tab passes it, also with a `tip`; an `IconButton` can say its reason to the keys. With the id of the button it stands in for, it keeps the focus. |
| `kit::hover_button(id, label, icon_name, c)` | An icon button that shows only while its row is hovered or the button has the focus from the keyboard. |
<!-- end -->

</details>
