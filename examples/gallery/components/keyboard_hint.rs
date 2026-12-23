use gpui_kit::*;
use tilework_gpui::kbd;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("list", list).narrow(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    kbd("secondary-shift-f", &c)
        // docs: end
        .into_any_element()
}

fn list(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: list
    let rows = [("New trip", "secondary-n"), ("Go to today", "g t")].map(|(name, keys)| {
        kit::still_row(name)
            .child(kit::lines(name, None, &c))
            .child(kbd(keys, &c))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
