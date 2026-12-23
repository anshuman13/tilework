use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let ring = div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(Spinner::new())
        .child("Saving…");
    let bar = div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child("Copying 12 of 30 photos")
        .child(Progress::new("copy", "Copying photos").done(0.4));
    let lines = div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(Skeleton::line(relative(0.5)))
        .child(Skeleton::line(relative(0.3)));
    let rows = [
        ("Short", ring),
        ("Its length is known", bar),
        ("A page that loads", lines),
    ];
    let rows = rows.map(|(when, shown)| {
        kit::still_row(when)
            .py(tokens::SPACE_12)
            .child(div().flex_1().min_w_0().text_color(c.fg_muted).child(when))
            .child(shown.flex_1().min_w_0())
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}
