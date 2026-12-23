use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("first", first), Sample::still("loading", loading)];

fn first(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: first
    let text = "Trips you plan show up here, the next one first.";
    kit::empty_state("calendar", "No trips yet", text, &c)
        .child(
            div()
                .pt(tokens::SPACE_8)
                .child(Button::new("plan", "Plan a trip").primary().icon("add")),
        )
        // docs: end
        .into_any_element()
}

fn loading(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: loading
    // The headers are known, so they show from the start.
    kit::group(kit::section("This week", &c), kit::loading("trips-loading", 3))
        // docs: end
        .into_any_element()
}
