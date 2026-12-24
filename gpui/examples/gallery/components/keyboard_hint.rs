use gpui_kit::*;
use tilework_gpui::kbd;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("beside", beside).centred(),
];

fn beside(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: beside
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child("Search in all trips with")
        .child(kbd("secondary-shift-f", &c))
        // docs: end
        .into_any_element()
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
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
        // docs: end
        .into_any_element()
}
