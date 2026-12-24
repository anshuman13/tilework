use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("bare", bare),
    Sample::still("states", states).narrow(),
];

fn bare(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: bare
    let row = kit::still_row("photos")
        .child(kit::lines("Photos of Oslo", None, &c))
        .child(
            div()
                .w(px(160.))
                .child(Progress::new("photos", "Copying photos of Oslo").done(0.4)),
        );
    // docs: end
    kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c).into_any_element()
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let text = div()
        .flex()
        .justify_between()
        .child("Copying photos")
        .child(kit::meta("14 of 35", c.fg_muted));
    let bar = Progress::new("photos", "Copying photos").done(14. / 35.);
    // docs: end
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(text)
        .child(bar)
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    let bars = [
        ("Looking for photos", Progress::new("unknown", "Looking for photos")),
        (
            "35 photos copied",
            Progress::new("ok", "Copying photos").done(1.).tone(Tone::Ok),
        ),
        (
            "Stopped at 24 of 35: Not connected",
            Progress::new("err", "Copying photos").done(24. / 35.).tone(Tone::Err),
        ),
    ];
    let bars = bars.map(|(text, bar)| div().flex().flex_col().gap(tokens::SPACE_8).child(text).child(bar));
    // docs: end
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        .children(bars)
        .into_any_element()
}
