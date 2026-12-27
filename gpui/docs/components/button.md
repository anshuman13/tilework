---
title: Button
group: Controls
summary: Starts an action, named in one or two words.
names: [Button, kit::primary, kit::primary_off, kit::action, kit::button, Rest]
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

### Looks

Fill the one main action with `primary`. The plain one with a border is for other actions, `quiet` is for headers and rows, and `danger` is for deleting.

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

### With an icon

An icon helps people find an action they use often. Set it by its name with `icon`.

![A filled Plan a trip button with a plus, and an Export button with a file](images/button-icon-light.png)

<details>
<summary>Code</summary>

<!-- code: icon -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_8)
    .child(Button::new("plan", "Plan a trip").primary().icon("add"))
    .child(Button::new("print", "Export").icon("file-pdf"))
```
<!-- end -->

</details>

### With a menu

When one of several ways to do the same is used most, put it on the button and the rest behind its arrow with `others`. When a press has to choose first, `menu` opens the ways from the whole button.

![A filled Book now button with an arrow in a part of its own, and an Add a leg button with an arrow at its end](images/button-split-light.png)

<details>
<summary>Code</summary>

<!-- code: split -->
```rust
let others = vec![
    Entry::new("Hold for a day", "history", |_, _| println!("held")),
    Entry::new("Ask for a price", "mail", |_, _| println!("asked")),
];
let book = Button::new("book", "Book now")
    .primary()
    .on_click(|_, _, _| println!("booked"))
    .others(others);
let ways = vec![
    Entry::new("By train", "", |_, _| println!("train")).about("Seven hours, with a view"),
    Entry::new("By plane", "", |_, _| println!("plane")).about("One hour"),
];
let add = Button::new("add", "Add a leg").icon("add").menu(ways);
```
<!-- end -->

</details>

## States

### Off and loading

Use `disabled` for what cannot be pressed now, and `loading` while the app works on it.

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

- To do something at once, such as saving or sharing
- Filled, for the one main action of a page or dialog

## When not to use

- To open another page, use a [link](link.md).
- For something that is on or off, use a [switch](switch.md).
- For an action people know by its icon, use an [icon button](icon-button.md).

## Do and don't

![Cancel beside a filled Save trip](images/button-do-light.png)

- Do start with a verb that says what happens.

![Two filled buttons, OK and Yes](images/button-dont-light.png)

- Don't fill two buttons on one page.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the button, also while it loads. It passes a disabled one without a `tip`. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses it. |

## Accessibility

A screen reader reads the text of the button and leaves out its icon.

## API

<details>
<summary>API</summary>

<!-- api -->
### Button

A button with a text: bordered, or `primary`, `danger` or `quiet`. Tab reaches it, and Enter and Space press it.

| Name | What it does |
| --- | --- |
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
| `.wide()` | As wide as what it is in, for the main action of a narrow pane. |
| `.round()` | With round ends, for a page whose tabs and chips are round too. Give all buttons of the page the same ends. |
| `.menu(entries)` | A press opens a menu under the button instead. An arrow at its end says so. |
| `.menu_above(entries)` | The same with the menu over the button, for one at the foot of the window. |
| `.back_to(field)` | What has the focus once the menu closes, such as the field that the button belongs to. Else the button keeps it. |
| `.note(text)` | Muted text after the label, such as the setting that goes with it. |
| `.focus(handle)` | Follows the focus with a handle of yours, to move the focus to the button with it. |

### Rest

Holds the buttons of a card for half a second after it took the place of another one, so that the second press of a double click does not answer what just came. Keep it in your view and pass what it says to `Button::disabled`.

| Name | What it does |
| --- | --- |
| `.of(card, cx)` | Whether `card`, the one that shows now, rests. It does from when it took the place of another. |
| `.start(cx)` | Starts a rest, for a card that came back. |
| `.now(cx)` | Whether it rests now, for a key that answers too. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::primary(id, label, icon_name, c)` | The page's one primary action: a filled capsule. Without an icon, pass "" as `icon_name`. A label longer than its row is cut. Tab reaches it, and Enter or Space presses it. |
| `kit::primary_off(id, label, icon_name, c)` | The primary button while it cannot be used. Tab passes it. With the id of the button it stands in for, it keeps the focus. |
| `kit::action(id, label, icon_name, c)` | A quiet text action with an icon, for page and section headers. Without one, pass "" as `icon_name`. A label longer than its row, such as a name in a Back button, is cut. Tab reaches it, and Enter or Space presses it. |
| `kit::button(id, label, c)` | A quiet bordered capsule for secondary actions in rows. A label longer than its row is cut. Tab reaches it, and Enter or Space presses it. |
<!-- end -->

</details>
