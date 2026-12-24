use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("banner", banner), Sample::still("part", part)];

fn banner(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: banner
    Banner::new("not-saved", Tone::Err, "Could not save the trip")
        .text("The server did not answer. Your changes are still here.")
        .button(Button::new("again", "Try again").on_click(|_, _, _| println!("again")))
        // docs: end
        .into_any_element()
}

fn part(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: part
    let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
    kit::group(
        kit::section("Weather", &c),
        kit::failed("Could not load the weather", Some(retry), &c),
    )
    // docs: end
    .into_any_element()
}
