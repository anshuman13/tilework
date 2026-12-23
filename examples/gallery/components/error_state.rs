use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("details", details).after(&[Act::Click(555., 18.)], 0.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
    kit::failed("Could not load the trips: Not connected", Some(retry), &c)
        // docs: end
        .into_any_element()
}

fn details(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: details
    let why = "Could not load the trips: missing field `city` at line 3 column 12";
    kit::failed(why, None, &c)
        // docs: end
        .min_h(px(64.))
        .into_any_element()
}
