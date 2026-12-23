use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child("Four days in Oslo")
        .child(Divider::new())
        .child(
            div()
                .flex()
                .gap(tokens::SPACE_12)
                .child("Train")
                .child(Divider::new().upright())
                .child("Hotel"),
        )
        .child(Divider::new().label("or"))
        .child("Two days in Bergen")
        // docs: end
        .into_any_element()
}
