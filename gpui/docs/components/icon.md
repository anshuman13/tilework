---
title: Icon
group: Content
summary: Draws a small, familiar picture beside a word.
names: [kit::icon, kit::hexagon, kit::tile, file_icon::icon, file_icon::kind_of, file_icon::folder_color]
also: [glyph, symbol, octicon, file type]
related: [icon-button, avatar]
since: 0.1.0
---

## Example

The name is that of a codicon or a mark, and a wrong one draws nothing.

![A grey calendar before the word Friday](images/icon-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_6)
    .child(kit::icon("calendar", tokens::ICON, c.fg_muted))
    .child("Friday")
```
<!-- end -->

</details>

## Variants

### Tile

At the start of a row, `kit::tile` puts the icon on a coloured ground that tells kinds of things apart.

![A row that starts with a book on a teal tile](images/icon-tile-light.png)

<details>
<summary>Code</summary>

<!-- code: tile -->
```rust
let row = kit::row("guidebook", &c)
    .child(kit::tile("book", c.hue_teal))
    .child(kit::lines("Guidebook", None, &c));
```
<!-- end -->

</details>

### Files

In a list of files, `file_icon::icon` finds the icon and its colour by the name.

![A folder, a Rust file and a picture, each with its own icon](images/icon-files-light.png)

<details>
<summary>Code</summary>

<!-- code: files -->
```rust
let icons = [
    file_icon::icon("docs", true, false),
    file_icon::icon("main.rs", false, false),
    file_icon::icon("photo.png", false, false),
];
```
<!-- end -->

</details>

### Marks

Take a `mark` for the state of one thing and a `hexagon` for how far a project is; `kit::hexagon` picks it.

![Nine round marks from a dashed ring to a dot, then five hexagons that fill up](images/icon-marks-light.png)

<details>
<summary>Code</summary>

<!-- code: marks -->
```rust
let icons = icons
    .iter()
    .map(|&(name, color)| kit::icon(name, tokens::ICON_LARGE, color));
div().flex().gap(tokens::SPACE_12).children(icons)
```
<!-- end -->

</details>

## When to use

- Before the text of a row or button
- A tile, for the kind of thing a row is

## When not to use

- For an action, use an [icon button](icon-button.md).
- For a person, use an [avatar](avatar.md).
- When it only decorates, leave it out.

## Do and don't

- Do take the size from the tokens: `ICON` or `ICON_SMALL`.
- Do use the same icon for the same thing everywhere.
- Don't give icons to only some rows of a list.

## Accessibility

Icons are not read out, so the word beside one must say the same.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::icon(name, size, color)` | A codicon by its name, such as "check", or one of our own marks: `mark-empty`, `-dashed`, `-working`, `-half`, `-question`, `-done`, `-failed`, `-minus` and `-dot`, `hexagon`, `hexagon-quarter`, `-half`, `-most` and `-done`, and `panels`. File icons are in `file_icon`. |
| `kit::hexagon(percent)` | The name of the hexagon that shows how far a project is, for `icon`. Only 100 is done. |
| `kit::tile(name, tone)` | A small square icon tile leading a row. |
| `file_icon::icon(name, dir, open)` | The 16px icon for a file, or a folder (open or shut). |
| `file_icon::kind_of(name)` | The icon of a file by its name or path, without drawing it. |
| `file_icon::folder_color(name)` | The colour of a folder by its name, as 0xrrggbb. |
<!-- end -->

</details>
