use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::toolbar;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let tools = toolbar("tools", "Map tools", &c)
        .child(IconButton::new("zoom-in", "Zoom in", "add"))
        .child(IconButton::new("zoom-out", "Zoom out", "remove"))
        .child(Divider::new().upright())
        .child(IconButton::new("pins", "Show pins", "pinned").on(true));
    let places = [("Harbour House", "Hotel"), ("Opera", "Museum"), ("Old Mill", "Dinner")]
        .map(|(name, kind)| Moment::new(name).when(kind).icon("location"));
    // docs: end
    div()
        .border_1()
        .border_color(c.border)
        .child(tools)
        .child(div().p(tokens::SPACE_16).child(Timeline::new(places)))
        .into_any_element()
}
