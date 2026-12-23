---
title: Icon button
group: Controls
summary: Starts an action with an icon people know, and names it in a tooltip.
names: [IconButton, kit::icon_button, kit::icon_button_off, kit::hover_button]
related: [button, tooltip, menu]
since: 0.1.0
---

## When to use

- For a common action whose icon needs no explanation, such as Search, Close or Refresh.
- For something that is on or off and shows it by its icon, such as Pin.
- In rows and headers, where a text would take too much room.

## When not to use

- If you have to think about which icon fits, use a button with a text.
- For more than three in a row, put the rest in a menu.

## Example

![A Search button and a Pin button, which is on and has a grey fill](images/icon-button-example-light.png)

With `on` the button is a toggle.

<!-- code: example -->
```rust
struct Note {
    pinned: bool,
}

impl Render for Note {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pin = cx.listener(|note, _, _, cx| {
            note.pinned = !note.pinned;
            cx.notify();
        });
        div()
            .flex()
            .gap(tokens::SPACE_4)
            .child(IconButton::new("search", "Search", "search"))
            .child(IconButton::new("pin", "Pin", "pinned").on(self.pinned).on_click(pin))
    }
}
```
<!-- end -->

## Variants

`kit::icon_button` is the one for rows. It returns a gpui element and shows its label only when you add `tip`. `kit::hover_button`
appears when the pointer is over its row.

![Two rows, Oslo and Bergen. The pointer is on Oslo, which shows an Archive button beside Edit](images/icon-button-in-rows-light.png)

<!-- code: in-rows -->
```rust
let rows = ["Oslo", "Bergen"].map(|name| {
    kit::row(name, &c)
        .aria_label(name)
        .child(kit::lines(name, None, &c))
        .child(kit::hover_button("archive", "Archive", "archive", &c).tip("Archive"))
        .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

## States

![A plain Pin button, one that is on, and a faded one](images/icon-button-states-light.png)

Rest the pointer on it and the label shows:

![A Pin button with the tooltip Pin to the top](images/icon-button-tooltip-light.png)

## Do and don't

- Do use one icon for one action in the whole app.
- Do name the action in the label: "Copy link", not "Link".
- Don't let `hover_button` be the only way to an action. The keyboard does not reach it. Put the action in the row's menu too.

## Accessibility

- A screen reader says the label, and whether a toggle is on.
- Tab reaches `IconButton`. The functions in `kit` are for the mouse only.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `IconButton` | A button with only an icon. Its label is the tooltip and what a screen reader says. |
| `IconButton::new(id, label, icon)` | A button that shows the codicon `icon`. |
| `.on(on)` | Makes it a toggle, lit while it is on. |
| `.disabled(disabled)` | Cannot be pressed now. |
| `.on_click(click)` | What a press does. |
| `kit::icon_button(id, label, icon_name, c)` | An icon button. `label` is what a screen reader says; show it with `tip` too. |
| `kit::icon_button_off(id, label, icon_name, c)` | The icon button while it cannot be used. |
| `kit::hover_button(id, label, icon_name, c)` | An icon button that shows only while its row is hovered. |
<!-- end -->
