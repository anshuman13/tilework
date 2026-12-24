use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("list", list).narrow(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    kit::card(&c)
        .p(tokens::SPACE_16)
        .gap(tokens::SPACE_8)
        .child(div().text_color(c.fg_strong).child("Weather in Oslo"))
        .child("Snow in the morning, clear after noon.")
        // docs: end
        .into_any_element()
}

fn list(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: list
    let days = ["Friday", "Saturday", "Sunday"]
        .map(|day| kit::row(day, &c).child(kit::lines(day, None, &c)).into_any_element());
    kit::list(days.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
