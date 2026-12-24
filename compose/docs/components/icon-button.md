---
title: Icon button
group: Actions
summary: An action shown as an icon alone.
names: [IconBtn]
related: [button, icon, menu]
since: 0.1.0
---

## When to use

- For an action people know by its icon: search, close, delete.
- At the end of a page header or a row, where words do not fit.
- For something that is on or off with one tap, such as a favourite, with `on`.

## When not to use

- When the icon alone is not clear, use a [`Button`](button.md) with an icon and a word.
- For the third action and beyond in a row or header, use a [`MoreButton`](menu.md).
- For the main action of a list, use a [`Fab`](fab.md).

## Example

<!-- code: IconBtnSample -->
```kotlin
var pinned by remember { mutableStateOf(true) }
IconBtn("pin", label = "Pin", onClick = { pinned = !pinned }, on = pinned)
```
<!-- end -->

## States

![Three icon buttons: a plain one, a chosen one and one that is off](images/icon-button-plain-chosen-off-light.png)

- `on` gives the icon the colour of the text.
- Change the icon as well when there is a filled form of it, such as `star-empty` and `star-full`.
- One that is off is faded and takes no taps.

## Do and don't

- Do use one icon for one action in the whole app.
- Do explain an unusual icon with a `Tooltip`.
- Don't show more than two icon buttons beside each other.

## Accessibility

- `label` is what TalkBack reads, so it says what the button does: "Delete", not "Trash can".
- The touch area is 48 by 48dp, whatever `iconSize` is.
- TalkBack says that a button that is `on` is chosen. Keep the same `label` for both: "Favourite".

## API

### IconBtn

An action shown as an icon; `label` is what TalkBack reads.

| Name | Type | Default | What it does |
|---|---|---|---|
| `icon` | `String` | required | The name of the icon. |
| `label` | `String` | required | What it does. TalkBack reads it. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `on` | `Boolean` | `false` | Shows it as chosen. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `tint` | `Color?` | `null` | The colour of the icon; null for the usual one. |
| `iconSize` | `Dp` | `Tokens.iconLg` | The size of the icon; the touch area stays 48dp. |
