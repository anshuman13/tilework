---
title: Icon
group: Marks and content
summary: Draws a small, familiar picture beside a word.
names: [kit::icon, kit::tile, file_icon::icon, file_icon::kind_of, file_icon::folder_color]
related: [icon-button, avatar]
since: 0.1.0
---

## When to use

- Before the text of a row or button.
- `kit::tile` for the kind of thing a row is.
- `file_icon::icon` for files and folders.

## When not to use

- As decoration.
- For an action, use an icon button.

## Example

![A calendar in grey, a green tick, an amber triangle and a red cross](images/icon-example-light.png)

The name is that of a codicon. A wrong name draws nothing.

<!-- code: example -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_16)
    .child(kit::icon("calendar", tokens::ICON, c.fg_muted))
    .child(kit::icon("check", tokens::ICON, c.ok))
    .child(kit::icon("warning", tokens::ICON, c.warn))
    .child(kit::icon("error", tokens::ICON, c.err))
```
<!-- end -->

## Variants

![Three rows that start with a coloured tile: Bookings, Guidebook and Costs](images/icon-tile-light.png)

<!-- code: tile -->
```rust
let rows = [
    ("Bookings", "calendar", c.hue_blue),
    ("Guidebook", "book", c.hue_teal),
    ("Costs", "credit-card", c.hue_amber),
]
.map(|(name, icon, color)| {
    kit::row(name, &c)
        .child(kit::tile(icon, color))
        .child(kit::lines(name, None, &c))
        .into_any_element()
});
kit::list(rows.into(), kit::TILE_INSET, &c)
```
<!-- end -->

![An open folder, a closed one and four files, each with the icon of its kind](images/icon-files-light.png)

<!-- code: files -->
```rust
let files = [
    ("src", true, true),
    ("docs", true, false),
    ("main.rs", false, false),
    ("page.tsx", false, false),
    ("notes.md", false, false),
    ("photo.png", false, false),
];
let files = files.map(|(name, folder, open)| {
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_6)
        .child(file_icon::icon(name, folder, open))
        .child(name)
});
```
<!-- end -->

## Do and don't

- Do take the size from the tokens: `ICON` or `ICON_SMALL`.
- Do use the same icon for the same thing everywhere.

## Accessibility

- Icons are not read out, so the word beside one must say the same.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::icon(name, size, color)` | A codicon by its name, such as "check". File icons are in `file_icon`. |
| `kit::tile(name, tone)` | A small square icon tile leading a row. |
| `file_icon::icon(name, dir, open)` | The 16px icon for a file, or a folder (open or shut). |
| `file_icon::kind_of(name)` | The icon of a file by its name or path, without drawing it. |
| `file_icon::folder_color(name)` | The colour of a folder by its name, as 0xrrggbb. |
<!-- end -->
