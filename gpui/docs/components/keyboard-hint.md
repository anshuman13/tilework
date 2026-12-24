---
title: Keyboard hint
group: Content
summary: Shows the keys of a shortcut the way the system writes them.
names: [kbd]
also: [kbd, keybinding, key cap, shortcut]
related: [tooltip, menu]
since: 0.1.0
---

## Example

`secondary` is ⌘ on a Mac and Ctrl elsewhere. A space separates two strokes.

![New trip, Search in all trips and Go to today, each with its keys at the right](images/keyboard-hint-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let rows = [
    ("New trip", "secondary-n"),
    ("Search in all trips", "secondary-shift-f"),
    ("Go to today", "g t"),
]
.map(|(name, keys)| {
    kit::still_row(name)
        .child(kit::lines(name, None, &c))
        .child(kbd(keys, &c))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## Variants

### In a sentence

Put the keys right after the words that say what they do.

![The words Search in all trips with, and after them the keys of the shortcut](images/keyboard-hint-beside-light.png)

<details>
<summary>Code</summary>

<!-- code: beside -->
```rust
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child("Search in all trips with")
    .child(kbd("secondary-shift-f", &c))
```
<!-- end -->

</details>

## When to use

- In a list of shortcuts, or beside an action people do often

## When not to use

- In a menu, use the `keys` of the [menu](menu.md) entry.

## Do and don't

- Do use the same string to show and to bind it.
- Don't write the keys as plain text. They differ from system to system.

## Accessibility

A screen reader says the names of the keys, such as "Command Shift F".

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kbd(keys, c)` | The keys of a shortcut as the system writes them: "cmd-shift-k" is ⇧⌘K on a Mac, and "secondary-k" is ⌘K there and Ctrl+K elsewhere. A space separates two strokes. A text that names no keys is shown as it is. A screen reader gets the names of the keys, such as "Command K". |
<!-- end -->

</details>
