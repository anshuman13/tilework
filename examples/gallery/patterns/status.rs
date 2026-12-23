use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("list", list), Sample::still("levels", levels)];

fn levels(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: levels
    let levels = [
        ("Not known", Tone::Neutral, "Nothing was heard, or it is not set"),
        ("On time", Tone::Ok, "As it should be"),
        ("Boarding", Tone::Info, "Happens now, and is fine"),
        ("Late", Tone::Warn, "Look at it soon"),
        ("Cancelled", Tone::Err, "Needs someone now"),
    ];
    let rows = levels.map(|(name, tone, means)| {
        kit::still_row(name)
            .child(
                div()
                    .flex_none()
                    .w(px(96.))
                    .flex()
                    .child(Tag::new(name, name).tone(tone)),
            )
            .child(div().flex_1().min_w_0().text_color(c.fg_muted).child(means))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn list(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: list
    // The worst first. A train that is on time needs no colour.
    let trains = [
        ("Bergen", "Leaves at 08:25", Some(("Cancelled", Tone::Err))),
        ("Trondheim", "Leaves at 09:02", Some(("12 min late", Tone::Warn))),
        ("Stavanger", "Leaves at 08:40", None),
    ];
    let rows = trains.map(|(to, when, state)| {
        let said = state.map_or("on time", |(name, _)| name);
        kit::row(to, &c)
            .aria_label(format!("{to}, {said}"))
            .child(kit::lines(to, Some(when.into()), &c))
            .children(state.map(|(name, tone)| Tag::new(name, name).tone(tone)))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
