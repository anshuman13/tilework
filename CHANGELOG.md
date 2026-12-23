# Changelog

The form is that of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). A version is `0.x`: a breaking change raises the
middle number and has a line that starts with "Breaking:".

## [Unreleased]

### Added

- `Modal::focus` puts the focus in a field as the dialog opens.
- A page for each component in `docs/components`, whose code, tables and pictures come from the source.
- `kit::TILE_INSET`, where the line between rows with a tile starts.

### Changed

- jiff 1, the version gpui-kit has.

### Fixed

- A disabled text field was faded twice and could hardly be read, and a disabled slider was not faded.

## [0.1.0] - 2026-12-23

### Added

- Colours for light and dark, sizes and the font Inter, with `Theme`, `Palettes` and `tokens`. `contrast::check` tells which
  of your own colours are hard to read.
- Buttons, links, checkboxes, switches, choices and form fields.
- `kit`: columns, cards, rows, states and other parts of a page.
- Dialogs, side panels, popovers, hover cards, menus, banners and toasts.
- Breadcrumbs, page numbers, accordions, trees, tables, long lists and the arrow keys over rows.
- A line chart over dates, and the small line of a table row.
- Codicons, and coloured icons for files and folders.
- The features `charts`, `fonts` and `file-icons`, on by default.
- A gallery with every component: `cargo run --example gallery`.

[Unreleased]: https://github.com/anshuman13/tilework-gpui/compare/v0.1.0...main
[0.1.0]: https://github.com/anshuman13/tilework-gpui/releases/tag/v0.1.0
