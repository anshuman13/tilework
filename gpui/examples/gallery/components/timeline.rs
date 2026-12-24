use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("detail", detail),
    Sample::still("steps", steps),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Timeline::new([
        Moment::new("Kim moved the trip to May").when("14:02").icon("calendar"),
        Moment::new("Alex booked the hotel").when("11:30").icon("home"),
        Moment::new("Trip made").when("Monday").icon("add"),
    ])
    // docs: end
    .into_any_element()
}

fn detail(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: detail
    Timeline::new([
        Moment::new("The hotel changed the price")
            .when("11:30")
            .text("From 2,500 to 2,900")
            .icon("warning")
            .tone(Tone::Warn),
        Moment::new("Trip made").when("Monday"),
    ])
    // docs: end
    .into_any_element()
}

fn steps(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: steps
    Timeline::new([
        Moment::new("Paid").icon("pass").tone(Tone::Ok),
        Moment::new("Booking the train").running(),
        Moment::new("Booking the hotel").ahead(),
    ])
    // docs: end
    .into_any_element()
}
