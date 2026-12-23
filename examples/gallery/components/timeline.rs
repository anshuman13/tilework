use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("steps", steps)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Timeline::new([
        Moment::new("Kim moved the trip to May").when("14:02"),
        Moment::new("The hotel changed the price")
            .when("11:30")
            .text("From 2,500 to 2,900, because the dates are new.")
            .icon("warning")
            .tone(Tone::Warn)
            .child(Button::new("see", "See the offer")),
        Moment::new("Trip made").when("Monday"),
    ])
    // docs: end
    .into_any_element()
}

fn steps(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: steps
    Timeline::new([
        Moment::new("Paid").icon("pass").tone(Tone::Ok),
        Moment::new("Booking the train")
            .text("This takes about a minute")
            .running(),
        Moment::new("Booking the hotel").ahead(),
        Moment::new("Tickets by email").ahead(),
    ])
    // docs: end
    .into_any_element()
}
