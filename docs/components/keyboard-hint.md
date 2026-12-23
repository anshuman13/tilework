---
title: Keyboard hint
group: Marks and content
summary: Shows the keys of a shortcut the way the system writes them.
names: [kbd]
related: [tooltip, menu]
since: 0.1.0
---

## When to use

- In a list of shortcuts.
- Beside an action that people do often enough to learn its keys.

## When not to use

- In a menu, use `kit::menu_item`, which has a place for the key.

## Example

![A list with New trip, Search and Go to today, each with its keys at the right](images/keyboard-hint-example-light.png)

`secondary` is the command key on a Mac and Ctrl elsewhere. Two strokes that follow each other stand apart by a space.

<!-- code: example -->
```rust
let rows = [
    ("New trip", "secondary-n"),
    ("Search", "secondary-shift-f"),
    ("Go to today", "g t"),
];
let rows = rows.map(|(name, keys)| {
    kit::still_row(name)
        .child(kit::lines(name, None, &c))
        .child(kbd(keys, &c))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

## Do and don't

- Do write the shortcut in one string, and use the same string to bind it.
- Don't show keys in a row that already has a button and a count.

## Accessibility

- A screen reader reads the signs as they are, and some leave out ⌘ and ⇧. Name the action beside it.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kbd(keys, c)` | The keys of a shortcut as the system writes them: "cmd-shift-k" is ⇧⌘K on a Mac, and "secondary-k" is ⌘K there and Ctrl+K elsewhere. Two strokes stand apart by a space. A text that names no keys is shown as it is. |
<!-- end -->
