use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Accordion::new("help")
        .open_part("Can I change the dates?", "Yes, until the day before you leave.")
        .part("Can I bring a dog?", "In the last coach.")
        .disabled_part("Can I bring a horse?")
        .one_at_a_time()
        // docs: end
        .into_any_element()
}
