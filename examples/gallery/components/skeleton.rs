use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", |_, _| {
        // docs: example
        kit::loading("trips-loading", 3)
            // docs: end
            .into_any_element()
    }),
    Sample::still("own", own).narrow(),
];

fn own(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: own
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(Skeleton::avatar())
        .child(Skeleton::line(px(160.)))
        // docs: end
        .into_any_element()
}
