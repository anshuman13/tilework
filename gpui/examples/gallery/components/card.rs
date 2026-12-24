use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::stat;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("list", list).narrow(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let left = Some(("800 left of 5,000".into(), Tone::Ok));
    kit::card(&c)
        .items_start()
        .p(tokens::SPACE_16)
        .gap(tokens::SPACE_12)
        .child(stat("Spent in Oslo", "4,200", left, &c))
        .child(Button::new("bills", "See the bills"))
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
