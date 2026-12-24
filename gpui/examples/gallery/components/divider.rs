use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("upright", upright).centred(),
    Sample::still("label", label).narrow(),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child("Four days in Oslo")
        .child(Divider::new())
        .child("Two days in Bergen")
        // docs: end
        .into_any_element()
}

fn upright(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: upright
    div()
        .flex()
        .gap(tokens::SPACE_12)
        .child("Train")
        .child(Divider::new().upright())
        .child("Hotel")
        // docs: end
        .into_any_element()
}

fn label(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: label
    Divider::new()
        .label("or")
        // docs: end
        .into_any_element()
}
