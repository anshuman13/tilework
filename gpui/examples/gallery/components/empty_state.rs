use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("group", group)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let text = "Trips you plan show up here, the next one first.";
    let plan = Button::new("plan", "Plan a trip").primary().icon("add");
    kit::empty_state("calendar", "No trips yet", text, &c)
        .child(div().pt(tokens::SPACE_8).child(plan))
        // docs: end
        .into_any_element()
}

fn group(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: group
    kit::group(kit::section("This week", &c), kit::empty("No trips this week", &c))
        // docs: end
        .into_any_element()
}
