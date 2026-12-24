use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("group", group)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let text = "Trips you plan show up here, the next one first.";
    kit::empty_state("calendar", "No trips yet", text, &c)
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
