---
title: Keyboard and mouse
group: Foundations
summary: An app has to work with the keys alone.
also: [shortcuts, hotkeys, focus, tab order]
related: [keyboard-hint, command-palette, menu, selection, accessibility]
since: 0.2.0
---

## Example

![Three buttons. The filled one, Save, has a white line just inside its edge](images/keyboard-focus-light.png)

<details>
<summary>Code</summary>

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

</details>

Press Tab, and a ring shows which control has the focus, inside the edge of a filled one.

## Keys

Tab stops once at a list, tree, toolbar or tabs, where arrows move, and passes a disabled control without `tip`.

| Key | What it does |
| --- | --- |
| Tab, Shift Tab | the next control or list, the one before; from a row, its own buttons first; closes a menu |
| ↑ ↓, Home, End | the next row, the one before, the first, the last; in a tree, menu or select, letters move too; in a calendar ↑ ↓ move a week, on a slider a step |
| Enter, Shift F10 | opens the row or presses the button; opens the row's right click menu |
| Shift ↑ ↓ | picks the next row too, where rows can be picked; with Home or End, all up to there |
| Space | presses the button, changes the check or picks the row |
| Escape, F8 | picks none, or closes what is on top; goes to the newest toast and back |

## Scrolling

`kit::page` and `Modal` scroll to the control Tab reaches, and `in_view::follow_focus` does it for your own scroll area.

## Do and don't

- Do put the focus in the first field when a form opens.
- Do focus the next row when one goes. `keys::over`, a dialog, a tag and a disabled control see to it themselves.
- Don't take the focus away while someone types.
- Don't hide the only way to an action behind a right click or a drag.

## All shortcuts

Your app binds these, and `Entry::keys` shows them in a menu. `secondary` is ⌘ on a Mac and Ctrl elsewhere.

![Eight common actions with their keys, such as Find a command and Save](images/keyboard-keys-light.png)

<details>
<summary>Code</summary>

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

</details>
