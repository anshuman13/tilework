use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("states", states)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    div()
        .flex()
        .gap(tokens::SPACE_16)
        .child(Link::new("trips", "All trips").on_click(|_, _, _| println!("to the trips")))
        .child(Link::new("timetable", "Timetable").url("https://example.com/timetable"))
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .gap(tokens::SPACE_16)
        .child(Link::new("plain", "All trips"))
        .child(Link::new("off", "All trips").disabled(true))
        .into_any_element()
}
