---
title: Icon
group: Content
summary: A picture for an action or a thing, by its name.
names: [TileworkIcon, hexagonOf, FileIcon, FileKind, fileKindOf, folderColor]
related: [icon-button, badge]
since: 0.1.0
---

## When to use

- Beside a word, to make a row or button faster to find.
- Alone, only where everyone knows it.

## When not to use

- For something that can be tapped, use an [icon button](icon-button.md).
- For the state of a row, use a [status dot](status-dot.md) or a [state icon](status-dot.md).
- For a person, use an [avatar](avatar.md).

## Example

![A calendar before a date, and a star in the accent colour](images/icon-example-light.png)

<!-- code: TileworkIconSample -->
```kotlin
Row(
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    verticalAlignment = Alignment.CenterVertically
) {
    TileworkIcon("calendar")
    Text("Saturday 14 March")
    TileworkIcon("star-full", desc = "Favourite", tint = palette.accent)
}
```
<!-- end -->

## Variants

### Names

The names are those of `Codicons`, and [Foundations](../foundations.md#icons) says how to pick one. Common ones are drawn with Lucide icons, so they are thin lines. An unknown name draws nothing.

![26 of the icons](images/icon-some-of-the-icons-light.png)

### Marks

Tilework has some of its own: a `mark` for the state of one thing, such as `mark-empty`, `mark-working` or `mark-done`, and a `hexagon` for how far a project is, from `hexagon` over `hexagon-half` to `hexagon-done`.

![Nine round marks, five hexagons that fill up and a drawing of panels](images/icon-marks-light.png)

### Files and folders

In a list of files, `FileIcon` finds the icon and its colour by the name. A folder can be open.

![A folder, a Kotlin file, a photo and a note, each with its own icon and colour](images/icon-files-light.png)

<!-- code: FileIconSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    listOf("docs/", "Garden.kt", "photo.png", "notes.md").forEach { name ->
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
            FileIcon(name.removeSuffix("/"), folder = name.endsWith("/"))
            Text(name.removeSuffix("/"))
        }
    }
}
```
<!-- end -->

### Sizes

Small beside small text, large when it stands alone. Set `size` to `Tokens.iconSm`, `Tokens.icon` or `Tokens.iconMd`.

![A calendar in three sizes](images/icon-sizes-light.png)

## Do and don't

- Do use one icon for one meaning in the whole app.
- Do use `Tokens.iconSm`, `Tokens.icon` or `Tokens.iconMd` for its size.
- Don't use an icon as decoration.

## Accessibility

- Without a `desc` TalkBack skips it, which is right when a text beside it says the same.
- It keeps its size when the text of the phone grows.

## API

### TileworkIcon

An icon by its codicon name, or one of our own marks, such as `mark-done` or `hexagon-half`; give `desc` only when no text beside it says the same.

| Name | Type | Default | What it does |
|---|---|---|---|
| `name` | `String` | required | The name of the icon; an unknown one draws nothing. |
| `desc` | `String?` | `null` | What TalkBack reads; null when text beside it says the same. |
| `size` | `Dp` | `Tokens.icon` | The width and height. It does not grow with the text size. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `tint` | `Color` | `LocalContentColor.current` | The colour. |

### hexagonOf

The name of the hexagon icon that shows how far a project is, 0 to 100; only 100 is done.

```kotlin
fun hexagonOf(percent: Int): String
```

### FileIcon

The coloured icon of a file or folder, by its name. The colours are the same in every theme.

| Name | Type | Default | What it does |
|---|---|---|---|
| `name` | `String` | required | The name or path of the file, or the name of the folder. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `folder` | `Boolean` | `false` | Whether it is a folder. |
| `open` | `Boolean` | `false` | Whether the folder is open. |
| `size` | `Dp` | `Tokens.icon` | The width and height. It does not grow with the text size. |
| `desc` | `String?` | `null` | What TalkBack reads; null when text beside it says the same. |

### FileKind

The icon of a file, without drawing it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `icon` | `String` | required | The name of a drawing for files, such as "kotlin", or of a `TileworkIcon`. |
| `color` | `Color` | required | Its colour, the same in every theme. |
| `glyph` | `Boolean` | required | Whether it is a drawing that only `FileIcon` has. |

### fileKindOf

The icon of a file by its name or path.

```kotlin
fun fileKindOf(name: String): FileKind
```

### folderColor

The colour of a folder by its name.

```kotlin
fun folderColor(name: String): Color
```
