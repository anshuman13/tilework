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
    Sample::still("own", own),
];

fn own(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: own
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12)
        .child(Skeleton::block(relative(1.), px(80.)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .child(Skeleton::avatar())
                .child(div().flex_1().child(Skeleton::line(relative(0.4)))),
        )
        // docs: end
        .into_any_element()
}
