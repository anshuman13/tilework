use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::toolbar;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example).narrow()];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    toolbar("tools", "Map tools", &c)
        .child(IconButton::new("zoom-in", "Zoom in", "add"))
        .child(IconButton::new("zoom-out", "Zoom out", "remove"))
        .child(Divider::new().upright())
        .child(IconButton::new("pins", "Show pins", "pinned").on(true))
        // docs: end
        .into_any_element()
}
