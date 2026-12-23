---
title: Button
group: Controls
summary: Starts an action, and says in one or two words which.
names: [Button, kit::primary, kit::primary_off, kit::action, kit::button]
related: [icon-button, link, menu]
since: 0.1.0
---

## When to use

- To do something at once, such as save or send.
- `primary` for the main action, at most one on a page.
- `danger` for the button that deletes, in the question before it.
- `quiet` in headers and rows.

## When not to use

- To go to another page, use a link.
- For an icon everyone knows, use an icon button.
- For on or off, use a switch.
- For more than three side by side, use a menu.

## Example

![A Cancel button beside a filled Save button](images/button-example-light.png)

While `loading` is true it shows a ring and takes no clicks.

<!-- code: example -->
```rust
struct Trip {
    saves: bool,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let save = cx.listener(|trip, _, _, cx| {
            trip.saves = true;
            cx.notify();
        });
        div()
            .flex()
            .gap(tokens::SPACE_8)
            .child(Button::new("cancel", "Cancel"))
            .child(
                Button::new("save", if self.saves { "Saving…" } else { "Save" })
                    .primary()
                    .loading(self.saves)
                    .on_click(save),
            )
    }
}
```
<!-- end -->

## Variants

![The four kinds side by side: Save is filled, Copy link has a border, Edit has neither, and Delete is red](images/button-kinds-light.png)

<!-- code: kinds -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_8)
    .child(Button::new("save", "Save").primary())
    .child(Button::new("share", "Copy link").icon("copy"))
    .child(Button::new("edit", "Edit").quiet().icon("edit"))
    .child(Button::new("delete", "Delete").danger())
```
<!-- end -->

With `others` the button is split. The arrow opens other ways to do the same.

![A bordered Copy link button with an arrow, a faded one, and a filled Book now button whose arrow has a menu open](images/button-split-light.png)

<!-- code: split -->
```rust
let others = vec![
    Entry::new("Book and pay later", "", |_, _| println!("later")),
    Entry::new("Hold for a day", "", |_, _| println!("hold")),
];
let book = Button::new("book", "Book now")
    .primary()
    .others(others)
    .on_click(|_, _, _| println!("booked"));
```
<!-- end -->

The functions in `kit` draw small actions for headers and rows. Tab does not reach them, so take `Button` when there is no other
way to the action.

![A section called Today with a quiet Add at its right, over a row with a Run now button](images/button-in-rows-light.png)

<!-- code: in-rows -->
```rust
let head = kit::section("Today", &c).child(kit::action("add", "Add", "add", &c));
let row = kit::still_row("summary")
    .child(kit::lines("Morning summary", Some("Every day at 07:00".into()), &c))
    .child(kit::button("run", "Run now", &c));
kit::group(head, kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c))
```
<!-- end -->

## States

![A row of faded buttons, and under it two buttons with a turning ring](images/button-states-light.png)

- **Focus** draws the border in the focus colour, for the keyboard only.
- **Disabled** fades it, and Tab skips it. Say why in `tip`.
- **Loading** puts a ring where the icon was. Change the text too: "Saving…".

## Do and don't

- Do start with a verb: "Save", "Copy link".
- Do put the primary button last in a dialog.
- Don't disable Save because a form is incomplete. Show what is missing.
- Don't place `danger` beside everyday actions.

## Accessibility

- Tab reaches it. Enter and Space press it.
- A screen reader says the label, and that it is unavailable while disabled or loading.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Button` | A button with a text: bordered, or `primary`, `danger` or `quiet`. Tab reaches it, and Enter and Space press it. |
| `Button::new(id, label)` | A bordered button for a secondary action. |
| `.primary()` | Filled: the one main action of a page or dialog. |
| `.danger()` | Filled in red: it deletes or drops something. |
| `.quiet()` | Without a border, for headers and rows. |
| `.icon(name)` | A codicon before the text, by its name. |
| `.tip(text)` | Text in a tooltip, such as why the button is disabled. |
| `.disabled(disabled)` | Cannot be pressed now. |
| `.loading(loading)` | Works on what was asked: it shows a turning ring and cannot be pressed again. |
| `.on_click(click)` | What a press does. |
| `.others(entries)` | Splits the button: a part with an arrow at its end opens other ways to do the same. |
| `kit::primary(id, label, icon_name, c)` | The page's one primary action: a filled capsule. |
| `kit::primary_off(id, label, icon_name, c)` | The primary button while it cannot be used. |
| `kit::action(id, label, icon_name, c)` | A quiet text action with an icon, for page and section headers. A label longer than its row, such as a name in a Back button, is cut. |
| `kit::button(id, label, c)` | A quiet bordered capsule for secondary actions in rows. |
<!-- end -->
