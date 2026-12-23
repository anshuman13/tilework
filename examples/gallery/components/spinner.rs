use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("sizes", sizes)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(Spinner::new())
        .child(kit::meta("Looking for trains…", c.fg_muted))
        // docs: end
        .into_any_element()
}

fn sizes(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_16)
        .child(Spinner::new().size(tokens::ICON_SMALL))
        .child(Spinner::new())
        .child(Spinner::new().size(tokens::SPACE_24).color(c.accent))
        .into_any_element()
}
