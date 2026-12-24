use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("sizes", sizes).centred(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(Spinner::new())
        .child(div().text_color(c.fg_muted).child("Looking for trains…"))
        // docs: end
        .into_any_element()
}

fn sizes(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: sizes
    let spinners = [
        ("ICON_SMALL", tokens::ICON_SMALL),
        ("ICON", tokens::ICON),
        ("SPACE_24", tokens::SPACE_24),
    ];
    let spinners = spinners.map(|(name, size)| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(Spinner::new().size(size))
            .child(name)
    });
    // docs: end
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(tokens::SPACE_24)
        .children(spinners)
        .into_any_element()
}
