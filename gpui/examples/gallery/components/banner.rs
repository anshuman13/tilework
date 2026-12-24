use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("tones", tones),
    Sample::still("text", text),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Banner::new("no-hotel", Tone::Warn, "This trip has no hotel")
        .button(Button::new("find", "Find one").on_click(|_, _, _| println!("search")))
        // docs: end
        .into_any_element()
}

fn tones(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: tones
    let banners = [
        Banner::new("info", Tone::Info, "The timetable changes on Sunday"),
        Banner::new("ok", Tone::Ok, "Everything is booked"),
        Banner::new("warn", Tone::Warn, "This trip has no hotel"),
        Banner::new("err", Tone::Err, "The payment did not go through"),
    ];
    // docs: end
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .children(banners)
        .into_any_element()
}

fn text(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: text
    Banner::new("strike", Tone::Info, "The night train does not run on Friday")
        .text("Your seat is moved to the train at 08:25 on Saturday.")
        .on_close(|_, _, _| println!("closed"))
        // docs: end
        .into_any_element()
}
