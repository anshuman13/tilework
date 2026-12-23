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
    Link::new("trips", "All trips")
        .on_click(|_, _, _| println!("to the trips"))
        // docs: end
        .into_any_element()
}

fn website(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: website
    Link::new("timetable", "Timetable")
        .url("https://example.com/timetable")
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    Link::new("off", "All trips")
        .disabled(true)
        // docs: end
        .into_any_element()
}
