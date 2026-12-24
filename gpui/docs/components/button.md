---
title: Button
group: Controls
summary: Starts an action, named in one or two words.
names: [Button, kit::primary, kit::primary_off, kit::action, kit::button]
also: [split button, button group, submit, call to action, cta]
related: [icon-button, link, menu]
since: 0.1.0
---

## Example

![A Cancel button beside a filled Save button](images/button-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_8)
    .child(Button::new("cancel", "Cancel"))
    .child(
        Button::new("save", "Save")
            .primary()
            .on_click(|_, _, _| println!("saved")),
    )
```
<!-- end -->

</details>

## Variants

![Save is filled, Copy link has a border, Edit has neither, and Delete is red](images/button-kinds-light.png)

<details>
<summary>Code</summary>

<!-- code: kinds -->
```rust
div()
    .flex()
    .flex_wrap()
    .justify_center()
    .gap(tokens::SPACE_8)
    .child(Button::new("save", "Save").primary())
    .child(Button::new("share", "Copy link"))
    .child(Button::new("edit", "Edit").quiet())
    .child(Button::new("delete", "Delete").danger())
```
<!-- end -->

</details>

## States

![A faded Save button, and a Saving button with a turning ring](images/button-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_8)
    .child(Button::new("off", "Save").primary().disabled(true))
    .child(Button::new("saving", "Saving…").primary().loading(true))
```
<!-- end -->

</details>

## When to use

- To do something at once
- Filled for the one main action

## When not to use

- A link, to open a page
- A switch, for on or off

## Do and don't

![Cancel beside a filled Save trip](images/button-do-light.png)

- Do start with a verb.

![Two filled buttons, OK and Yes](images/button-dont-light.png)

- Don't fill two buttons.

## Keyboard

Tab reaches it, also while it loads, and passes a disabled one without a `tip`. Enter and Space press it.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Button` | A button with a text: bordered, or `primary`, `danger` or `quiet`. Tab reaches it, and Enter and Space press it. |
| `Button::new(id, label)` | A bordered button for a secondary action. |
| `.primary()` | Filled: the one main action of a page or dialog. |
| `.danger()` | Filled in red: it deletes or drops something. |
| `.quiet()` | Without a border, for headers and rows. |
| `.icon(name)` | A codicon before the text, by its name. |
| `.tip(text)` | Text in a tooltip, under the pointer and on the focus from the keyboard. Tab reaches a disabled button that has one, so say there why it is disabled. |
| `.disabled(disabled)` | Cannot be pressed now. Tab passes it, unless it has a `tip`. If it has the focus by then, it keeps it. |
| `.loading(loading)` | Works on what was asked: it shows a turning ring, cannot be pressed again and keeps the focus. |
| `.on_click(click)` | What a press does. |
| `.others(entries)` | Splits the button: a part with an arrow at its end opens other ways to do the same. |
| `kit::primary(id, label, icon_name, c)` | The page's one primary action: a filled capsule. A label longer than its row is cut. Tab reaches it, and Enter or Space presses it. |
| `kit::primary_off(id, label, icon_name, c)` | The primary button while it cannot be used. Tab passes it. With the id of the button it stands in for, it keeps the focus. |
| `kit::action(id, label, icon_name, c)` | A quiet text action with an icon, for page and section headers. A label longer than its row, such as a name in a Back button, is cut. Tab reaches it, and Enter or Space presses it. |
| `kit::button(id, label, c)` | A quiet bordered capsule for secondary actions in rows. A label longer than its row is cut. Tab reaches it, and Enter or Space presses it. |
<!-- end -->

</details>
