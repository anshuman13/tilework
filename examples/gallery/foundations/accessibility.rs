use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("colour", colour)];

fn colour(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: colour
    let trains = [
        ("Bergen", "Cancelled", Tone::Err),
        ("Trondheim", "12 min late", Tone::Warn),
        ("Stavanger", "On time", Tone::Ok),
    ];
    let rows = trains.map(|(to, state, tone)| {
        kit::row(to, &c)
            .aria_label(format!("{to}, {state}"))
            .child(kit::lines(to, None, &c))
            .child(Tag::new(to, state).tone(tone))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
