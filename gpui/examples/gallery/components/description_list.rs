use gpui_kit::*;
use tilework_gpui::facts;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example).narrow()];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let hotel = [
        ("Address", "Example Street 12, Oslo"),
        ("Check in", "From 15:00"),
        ("Breakfast", "7:00 to 10:00"),
        (
            "Getting there",
            "Take tram 12 from the station to the harbour, then walk for five minutes along the water.",
        ),
    ];
    facts(hotel, &c)
        // docs: end
        .into_any_element()
}
