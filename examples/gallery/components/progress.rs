use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::still("example", example), Sample::still("states", states)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let (done, all) = (14, 35);
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(
            div()
                .flex()
                .justify_between()
                .child("Copying photos")
                .child(kit::meta(format!("{done} of {all}"), c.fg_muted)),
        )
        .child(Progress::new("photos", "Copying photos").done(done as f32 / all as f32))
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Progress::new("unknown", "Copying photos"))
        .child(Progress::new("ok", "Copying photos").done(1.).tone(Tone::Ok))
        .child(Progress::new("err", "Copying photos").done(0.7).tone(Tone::Err))
        .into_any_element()
}
