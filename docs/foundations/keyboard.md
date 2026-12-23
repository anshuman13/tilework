---
title: Keyboard and mouse
group: Foundations
summary: Lets people do everything with the keys, and faster things with the mouse.
related: [keyboard-hint, command-palette, menu, selection, accessibility]
since: 0.2.0
---

## Where the keyboard is

![Three buttons. The second has a violet line around it](images/keyboard-focus-light.png)

<!-- code: focus -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_8)
    .child(Button::new("save", "Save").primary())
    .child(Button::new("copy", "Copy link"))
    .child(Button::new("cancel", "Cancel").quiet())
```
<!-- end -->

The ring shows only while people use the keys. Each component draws its own.

- Tab follows the order of reading.
- A list, tabs or a segmented control is one stop. The arrow keys move inside.
- A dialog keeps Tab inside, then gives the focus back.
- When a row goes, focus the one after it.

## Keys that mean the same everywhere

| Key | What it does |
| --- | --- |
| Tab, Shift Tab | the next control, the one before |
| ↑ ↓ | the next row, the one before |
| Enter | opens the row, or presses the button |
| Space | presses the button, or changes the check |
| Escape | closes what is on top |
| Home, End | the first and the last |

`keys::over` gives a page of rows the arrow keys and Enter.

## Shortcuts

![Eight common actions with their keys, such as Find a command and Save](images/keyboard-keys-light.png)

<!-- code: keys -->
```rust
let common = [
    ("Find a command", "secondary-k"),
    ("Find in this page", "secondary-f"),
    ("New", "secondary-n"),
    ("Save", "secondary-s"),
    ("Undo", "secondary-z"),
    ("Pick all", "secondary-a"),
    ("Close the tab", "secondary-w"),
    ("Settings", "secondary-,"),
];
let rows = common.map(|(name, keys)| {
    kit::still_row(name)
        .child(kit::lines(name, None, &c))
        .child(kbd(keys, &c))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

Use the keys people know. Your app binds them; the library does not. `secondary` is ⌘ on a Mac and Ctrl elsewhere.

Show a shortcut in the menu, the tooltip and `CommandPalette`.

## The mouse

| With the mouse | What it does | Where it is without one |
| --- | --- | --- |
| Click | opens or chooses | Enter |
| Click with Shift, or with ⌘ or Ctrl | picks several rows, with `Selection` | shortcuts of the app |
| Right click | a menu for that row, with `menu::on_right_click` | the same menu behind `menu::button` |
| Rest on something | its name or a little more, with a tooltip or `hover_card` | the page it leads to |
| Drag | moves or sizes something | buttons or a menu that do the same |

A row that can be clicked changes colour under the pointer.

## Do and don't

- Do put the focus in the first field when a dialog with a form opens.
- Don't take the focus away while someone types.
- Don't hide the only way to an action behind a right click.
