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
        Spinner::new().size(tokens::ICON_SMALL),
        Spinner::new(),
        Spinner::new().size(tokens::SPACE_24),
    ];
    // docs: end
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_16)
        .children(spinners)
        .into_any_element()
}
