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

The ring shows only when people use the keys, so press Tab to see it here. Each component draws it by itself, in `focus`.

- Tab goes through a page from the top left to the bottom right, in the order it is read.
- A list, a row of tabs or a segmented control is one stop for Tab. The arrow keys move inside.
- A dialog keeps Tab inside, and gives the focus back to where it was.
- When your app takes a row away, put the focus on the one after it.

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

Use the keys people know from other apps before you make up new ones. `secondary` is the command key on a Mac and Ctrl elsewhere. Your
app binds these keys, because the library binds none of its own for them. Leave the keys of the system alone, such as ⌘Q, ⌘H and Alt F4.

Show a shortcut where its action is: in the menu, in the tooltip and in `CommandPalette`.

## The mouse

| With the mouse | What it does | Where it is without one |
| --- | --- | --- |
| Click | opens or chooses | Enter |
| Click with Shift, or with ⌘ or Ctrl | picks several rows, with `Selection` | shortcuts of the app |
| Right click | a menu for that row, with `menu::on_right_click` | the same menu behind `menu::button` |
| Rest on something | its name or a little more, with a tooltip or `hover_card` | the page it leads to |
| Drag | moves or sizes something | buttons or a menu that do the same |

A pointer over a row changes its colour if the row can be clicked. Show a button that appears only then also in the menu of the row.

## Do and don't

- Do try each page once without the mouse before it is done.
- Do put the focus in the first field when a dialog with a form opens.
- Don't take the focus away while someone types.
- Don't bind a single letter where people can type.
- Don't hide the only way to an action behind a right click.
