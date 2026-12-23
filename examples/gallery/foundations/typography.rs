use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("sizes", sizes),
    Sample::still("weights", weights),
    Sample::still("fonts", fonts),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let rows = [("Hotel", "1 240 kr"), ("Train", "890 kr")].map(|(name, price)| {
        kit::still_row(name)
            .child(kit::lines(name, Some("Booked on 2 May".into()), &c))
            .child(kit::end(price, c.fg_muted))
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        .child(kit::title_bar("Bergen", Some("3 nights in May".into()), &c))
        .child(kit::group(
            kit::section("Bookings", &c),
            kit::list(rows.into(), kit::ROW_PAD, &c),
        ))
        // docs: end
        .into_any_element()
}

fn shown(name: &'static str, text: Div, what: String, cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    kit::still_row(name)
        .child(div().flex_1().min_w_0().child(text.text_color(c.fg_strong)))
        .child(
            div()
                .flex_none()
                .w(px(300.))
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.fg_muted)
                .child(what),
        )
        .into_any_element()
}

fn sizes(_: &mut Window, cx: &mut App) -> AnyElement {
    let sizes = [
        (
            "TEXT_LARGE_TITLE",
            tokens::TEXT_LARGE_TITLE,
            "the page, and a number it is about",
        ),
        ("TEXT_HEADING", tokens::TEXT_HEADING, "a part of a text that is read"),
        ("TEXT_TITLE", tokens::TEXT_TITLE, "a dialog or a part"),
        ("TEXT_BODY", tokens::TEXT_BODY, "rows, fields and text"),
        ("TEXT_SMALL", tokens::TEXT_SMALL, "buttons, descriptions"),
        ("TEXT_META", tokens::TEXT_META, "tags, counts, errors"),
    ];
    let rows = sizes.map(|(name, size, what)| {
        let what = format!("{name}, {} px: {what}", f32::from(size));
        shown(name, div().text_size(size).child("Four days"), what, cx)
    });
    kit::list(rows.into(), kit::ROW_PAD, &Theme::of(cx).c).into_any_element()
}

fn weights(_: &mut Window, cx: &mut App) -> AnyElement {
    let weights = [
        ("Normal", FontWeight::NORMAL, "text and descriptions"),
        ("Medium", FontWeight::MEDIUM, "buttons, page titles and the chosen row"),
        ("Semibold", FontWeight::SEMIBOLD, "the label over a group"),
    ];
    let rows = weights.map(|(name, weight, what)| {
        shown(
            name,
            div().font_weight(weight).child("Four days in Oslo"),
            format!("{name}: {what}"),
            cx,
        )
    });
    kit::list(rows.into(), kit::ROW_PAD, &Theme::of(cx).c).into_any_element()
}

fn fonts(_: &mut Window, cx: &mut App) -> AnyElement {
    let code = div()
        .font_family(tokens::FONT_CODE)
        .text_size(tokens::CODE)
        .child("let nights = 4;");
    let rows = vec![
        shown("ui", div().child("Four days in Oslo"), "FONT_UI: everything".into(), cx),
        shown("code", code, "FONT_CODE: code, paths and output".into(), cx),
    ];
    kit::list(rows, kit::ROW_PAD, &Theme::of(cx).c).into_any_element()
}
