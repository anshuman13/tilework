use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("before-after", before_after)];

fn before_after(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let pairs = [
        ("Submit", "Save trip"),
        ("Are you sure?", "Delete the trip to Bergen?"),
        (
            "Oops! Something went wrong.",
            "Could not save the trip. Check your connection.",
        ),
        ("Invalid date", "The end is before the start"),
        ("No data", "No trips yet"),
        ("Enable Notifications", "Tell me when a train is late"),
        ("Please wait while we process your request", "Booking…"),
    ];
    let line = |before: AnyElement, after: AnyElement| {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .gap(tokens::SPACE_16)
            .child(div().flex_1().min_w_0().child(before))
            .child(div().flex_1().min_w_0().child(after))
    };
    let mark = |name, color, text: &'static str, ink| {
        div()
            .flex()
            .gap(tokens::SPACE_8)
            .child(div().pt(tokens::SPACE_4).child(kit::icon(name, tokens::ICON, color)))
            .child(div().flex_1().min_w_0().text_color(ink).child(text))
            .into_any_element()
    };
    let rows = pairs.map(|(before, after)| {
        kit::still_row(before)
            .child(line(
                mark("close", c.err, before, c.fg_muted),
                mark("check", c.ok, after, c.fg_strong),
            ))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c).into_any_element()
}
