use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("states", states)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Accordion::new("help")
        .open_part("Can I change the dates?", "Yes, until the day before you leave.")
        .part("Can I bring a dog?", "In the last coach.")
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    Accordion::new("states")
        .part("Can I bring a dog?", "In the last coach.")
        .disabled_part("Can I bring a horse?")
        // docs: end
        .into_any_element()
}
