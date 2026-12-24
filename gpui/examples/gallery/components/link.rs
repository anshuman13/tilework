use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("website", website).centred(),
    Sample::still("states", states).centred(),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_4)
        .child("Oslo is one of 12 trips.")
        .child(Link::new("trips", "See all trips").on_click(|_, _, _| println!("to the trips")))
        // docs: end
        .into_any_element()
}

fn website(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: website
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_4)
        .child("The night train leaves at 23:03.")
        .child(Link::new("timetable", "Timetable").url("https://example.com/timetable"))
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    Link::new("off", "See all trips")
        .disabled(true)
        // docs: end
        .into_any_element()
}
