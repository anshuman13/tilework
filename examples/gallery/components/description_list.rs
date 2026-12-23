use gpui_kit::*;
use tilework_gpui::facts;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let hotel = [
        ("Address", "Example Street 12, Oslo"),
        ("Check in", "From 15:00"),
        (
            "Rules",
            "Quiet from 23:00 to 07:00. Pets are welcome in the rooms on the ground floor, for a small fee.",
        ),
    ];
    facts(hotel, &c)
        // docs: end
        .into_any_element()
}
