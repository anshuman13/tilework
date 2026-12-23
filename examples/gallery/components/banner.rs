use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("tones", tones)];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Banner::new("no-hotel", Tone::Warn, "This trip has no hotel")
        .text("Rooms in Oslo go fast in May.")
        .button(Button::new("find", "Find one").on_click(|_, _, _| println!("search")))
        .on_close(|_, _, _| println!("closed"))
        // docs: end
        .into_any_element()
}

fn tones(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Banner::new("info", Tone::Info, "The timetable changes on Sunday"))
        .child(Banner::new("ok", Tone::Ok, "Everything is booked"))
        .child(Banner::new("warn", Tone::Warn, "This trip has no hotel"))
        .child(Banner::new("err", Tone::Err, "The payment did not go through"))
        .into_any_element()
}
