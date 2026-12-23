use gpui_kit::*;
use tilework_gpui::file_icon;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("tile", tile),
    Sample::still("files", files),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    div()
        .flex()
        .gap(tokens::SPACE_16)
        .child(kit::icon("calendar", tokens::ICON, c.fg_muted))
        .child(kit::icon("check", tokens::ICON, c.ok))
        .child(kit::icon("warning", tokens::ICON, c.warn))
        .child(kit::icon("error", tokens::ICON, c.err))
        // docs: end
        .into_any_element()
}

fn tile(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: tile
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
        // docs: end
        .into_any_element()
}

fn files(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: files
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
    // docs: end
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_16)
        .children(files)
        .into_any_element()
}
