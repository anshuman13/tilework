use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).narrow(),
    Sample::still("label", label).narrow(),
    Sample::still("states", states).narrow(),
];

fn example(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: example
    Progress::new("photos", "Copying photos")
        .done(0.4)
        // docs: end
        .into_any_element()
}

fn label(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: label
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
        Progress::new("unknown", "Copying photos"),
        Progress::new("ok", "Copying photos").done(1.).tone(Tone::Ok),
        Progress::new("err", "Copying photos").done(0.7).tone(Tone::Err),
    ];
    // docs: end
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        .children(bars)
        .into_any_element()
}
