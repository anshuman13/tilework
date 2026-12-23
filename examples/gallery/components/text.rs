use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).centred(),
    Sample::still("sizes", sizes),
    Sample::still("cut", cut).centred(),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_4)
        .child(
            div()
                .text_size(tokens::TEXT_TITLE)
                .text_color(c.fg_strong)
                .child("The way there"),
        )
        .child("The night train leaves at 23:03 and is in Oslo for breakfast.")
        .child(
            div()
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.fg_muted)
                .child("Changed on 22 Dec"),
        )
        // docs: end
        .into_any_element()
}

fn sizes(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: sizes
    let sizes = [
        ("TEXT_LARGE_TITLE", tokens::TEXT_LARGE_TITLE),
        ("TEXT_TITLE", tokens::TEXT_TITLE),
        ("TEXT_BODY", tokens::TEXT_BODY),
        ("TEXT_SMALL", tokens::TEXT_SMALL),
        ("TEXT_META", tokens::TEXT_META),
    ];
    // docs: end
    let rows = sizes.map(|(name, size)| {
        kit::still_row(name)
            .flex_wrap()
            .gap_y_0()
            .child(
                div()
                    .flex_grow_1()
                    .text_size(size)
                    .text_color(c.fg_strong)
                    .child("Four days in Oslo"),
            )
            .child(
                div()
                    .text_size(tokens::TEXT_SMALL)
                    .text_color(c.fg_muted)
                    .child(format!("{name}, {} px", f32::from(size))),
            )
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c).into_any_element()
}

fn cut(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: cut
    div()
        .w(px(260.))
        .child(kit::cut("One line that is cut where its room ends"))
        // docs: end
        .into_any_element()
}
