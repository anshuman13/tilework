use gpui_kit::*;
use tilework_gpui::file_icon;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("tile", tile).narrow(),
    Sample::still("files", files).centred(),
    Sample::still("marks", marks).centred(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_6)
        .child(kit::icon("calendar", tokens::ICON, c.fg_muted))
        .child("Friday")
        // docs: end
        .into_any_element()
}

fn tile(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: tile
    let row = kit::row("guidebook", &c)
        .child(kit::tile("book", c.hue_teal))
        .child(kit::lines("Guidebook", None, &c));
    // docs: end
    kit::list(vec![row.into_any_element()], kit::TILE_INSET, &c).into_any_element()
}

fn files(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: files
    let icons = [
        file_icon::icon("docs", true, false),
        file_icon::icon("main.rs", false, false),
        file_icon::icon("photo.png", false, false),
    ];
    // docs: end
    let files = icons.into_iter().zip(["docs", "main.rs", "photo.png"]);
    let files = files.map(|(icon, name)| div().flex().items_center().gap(tokens::SPACE_6).child(icon).child(name));
    div().flex().gap(tokens::SPACE_16).children(files).into_any_element()
}

fn marks(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let states = [
        ("mark-dashed", c.fg_muted),
        ("mark-empty", c.fg_muted),
        ("mark-working", c.modified),
        ("mark-half", c.modified),
        ("mark-question", c.modified),
        ("mark-done", c.ok),
        ("mark-failed", c.err),
        ("mark-minus", c.fg_muted),
        ("mark-dot", c.accent),
    ];
    let whole = [
        ("hexagon", c.fg_muted),
        ("hexagon-quarter", c.modified),
        ("hexagon-half", c.modified),
        ("hexagon-most", c.modified),
        ("hexagon-done", c.ok),
        ("panels", c.fg_muted),
        ("screen-full", c.fg_muted),
    ];
    let line = |icons: &[(&str, Hsla)]| {
        // docs: marks
        let icons = icons
            .iter()
            .map(|&(name, color)| kit::icon(name, tokens::ICON_LARGE, color));
        div().flex().gap(tokens::SPACE_12).children(icons)
        // docs: end
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(line(&states))
        .child(line(&whole))
        .into_any_element()
}
