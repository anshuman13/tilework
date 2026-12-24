---
title: Icon
group: Content
summary: A picture for an action or a thing, by its name.
names: [TileworkIcon]
related: [icon-button, badge]
since: 0.1.0
---

## When to use

- Beside a word, to make a row or button faster to find.
- Alone, only where everyone knows it.

## When not to use

- For something that can be tapped, use an [`IconBtn`](icon-button.md).
- For the state of a row, use a [`StatusDot`](status-dot.md) or a [`StateIcon`](status-dot.md).
- For a person, use an [`Avatar`](avatar.md).

## Example

<!-- code: TileworkIconSample -->
```kotlin
TileworkIcon("star-full", desc = "Favourite", tint = palette.accent)
```
<!-- end -->

## Variants

![26 of the icons](images/icon-some-of-the-icons-light.png)

The names are those of `Codicons`. Common ones are drawn with Lucide icons, so they are thin lines. An unknown name draws nothing.

### Sizes

![A calendar in three sizes](images/icon-sizes-light.png)

Small beside small text, large when it stands alone.

## Do and don't

- Do use one icon for one meaning in the whole app.
- Do use `Tokens.iconSm`, `Tokens.icon` or `Tokens.iconMd` for its size.
- Don't use an icon as decoration.

## Accessibility

- Without a `desc` TalkBack skips it, which is right when a text beside it says the same.
- It keeps its size when the text of the phone grows.

## API

### TileworkIcon

An icon by its codicon name; give `desc` only when no text beside it says the same.

| Name | Type | Default | What it does |
|---|---|---|---|
| `name` | `String` | required | The name of the icon; an unknown one draws nothing. |
| `desc` | `String?` | `null` | What TalkBack reads; null when text beside it says the same. |
| `size` | `Dp` | `Tokens.icon` | The width and height. It does not grow with the text size. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `tint` | `Color` | `LocalContentColor.current` | The colour. |
