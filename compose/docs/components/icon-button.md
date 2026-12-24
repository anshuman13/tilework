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

- When the icon alone is not clear, use a [button](button.md) with an icon and a word.
- For the third action and beyond in a row or header, use a [menu behind three dots](menu.md).
- For the main action of a list, use a [floating button](fab.md).

## Example

![A pencil, a filled star that is chosen, and a bin](images/icon-button-example-light.png)

<!-- code: IconBtnSample -->
```kotlin
var liked by remember { mutableStateOf(true) }
val star = if (liked) "star-full" else "star-empty"
Row {
    IconBtn("edit", label = "Edit", onClick = {})
    IconBtn(star, label = "Favourite", onClick = { liked = !liked }, on = liked)
    IconBtn("trash", label = "Delete", onClick = {})
}
```
<!-- end -->

## States

From left to right: plain, chosen and off. `on` marks the chosen one; change the icon as well when it has a filled form, such as `star-empty` and `star-full`. One that is off is faded and takes no taps.

![A pencil, a filled star and a faded bin](images/icon-button-plain-chosen-off-light.png)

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
