//! The parts of a page of `docs` as the gallery draws them.

use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::*;

use super::components::Page;

// Lines that are read stand further apart than those of a list.
const LINE: Pixels = px(22.);

fn markdown(id: String, text: &str) -> Div {
    div()
        .line_height(LINE)
        .child(TextView::markdown(SharedString::from(id), text.to_owned()).selectable(true))
}

pub fn heading(title: &str, first: bool, c: &Colors) -> Div {
    div()
        .when(!first, |d| d.pt(tokens::SPACE_16))
        .text_size(tokens::TEXT_HEADING)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c.fg_strong)
        .child(title.to_owned())
}

pub fn text(page: &Page, i: usize, text: &str) -> AnyElement {
    markdown(format!("{}-{i}", page.slug), text).into_any_element()
}

/// What to do and not to do, each with its mark.
pub fn advice(page: &Page, i: usize, lines: &[(bool, String)], cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = lines.iter().enumerate().map(|(n, (good, line))| {
        let (name, color) = if *good { ("pass", c.ok) } else { ("circle-slash", c.err) };
        div()
            .flex()
            .gap(tokens::SPACE_8)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(LINE)
                    .child(kit::icon(name, px(16.), color)),
            )
            .child(markdown(format!("{}-{i}-{n}", page.slug), line).flex_1().min_w_0())
    });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .children(rows)
        .into_any_element()
}

pub fn code(page: &Page, i: usize, code: &str, cx: &App) -> AnyElement {
    code_block(
        format!("{}-{i}-code", page.slug),
        code.to_owned(),
        "rust",
        &Theme::of(cx).c,
    )
    .into_any_element()
}

/// Each name over what it does.
pub fn api(page: &Page, rows: &[(String, String)], cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = rows.iter().enumerate().map(|(i, (name, does))| {
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_2)
            .px(kit::ROW_PAD)
            .py(tokens::SPACE_8)
            .child(
                div()
                    .font_family(tokens::FONT_CODE)
                    .text_size(tokens::CODE)
                    .text_color(c.fg_strong)
                    .child(name.clone()),
            )
            .child(markdown(format!("{}-api-{i}", page.slug), does).text_color(c.fg_muted))
            .into_any_element()
    });
    kit::list(rows.collect(), kit::ROW_PAD, &c).into_any_element()
}
