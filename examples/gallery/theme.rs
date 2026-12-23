//! The two pages that are about no component: the colours and the sizes.

use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::*;

pub struct Extra {
    pub name: &'static str,
    pub summary: &'static str,
    pub draw: fn(&mut App) -> AnyElement,
}

pub const GROUP: &str = "Theme";

pub const EXTRAS: [Extra; 2] = [
    Extra {
        name: "Colours",
        summary: "The colours of the theme in use",
        draw: colours,
    },
    Extra {
        name: "Type and sizes",
        summary: "Text sizes, spaces and corners from the tokens",
        draw: sizes,
    },
];

fn stack() -> Div {
    div().flex().flex_col().gap(tokens::SPACE_24)
}

fn case(name: &'static str, body: impl IntoElement, cx: &App) -> Div {
    kit::group(kit::section(name, &Theme::of(cx).c), body)
}

fn colours(cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let groups = [
        (
            "Surfaces",
            vec![
                ("surf_bg", c.surf_bg),
                ("surf_sidebar", c.surf_sidebar),
                ("surf_chrome", c.surf_chrome),
                ("surf_panel", c.surf_panel),
                ("surf_overlay", c.surf_overlay),
                ("surf_card", c.surf_card),
                ("card", c.card),
                ("segment_on", c.segment_on),
                ("card_hover", c.card_hover),
                ("field", c.field),
                ("list_hover", c.list_hover),
                ("list_selected", c.list_selected),
                ("list_focus_selected", c.list_focus_selected),
                ("accent_soft", c.accent_soft),
            ],
        ),
        (
            "Lines and controls",
            vec![
                ("border", c.border),
                ("border_card", c.border_card),
                ("border_strong", c.border_strong),
                ("control", c.control),
                ("scroll_thumb", c.scroll_thumb),
                ("selection", c.selection),
                ("focus", c.focus),
            ],
        ),
        (
            "Text and states",
            vec![
                ("fg", c.fg),
                ("fg_strong", c.fg_strong),
                ("fg_muted", c.fg_muted),
                ("accent", c.accent),
                ("accent_2", c.accent_2),
                ("primary", c.primary),
                ("on_primary", c.on_primary),
                ("knob", c.knob),
                ("ok", c.ok),
                ("modified", c.modified),
                ("warn", c.warn),
                ("err", c.err),
                ("err_fill", c.err_fill),
                ("on_err_fill", c.on_err_fill),
            ],
        ),
        (
            "Hues",
            vec![
                ("hue_violet", c.hue_violet),
                ("hue_amber", c.hue_amber),
                ("hue_teal", c.hue_teal),
                ("hue_blue", c.hue_blue),
                ("hue_magenta", c.hue_magenta),
                ("hue_green", c.hue_green),
                ("hue_sky", c.hue_sky),
                ("hue_orange", c.hue_orange),
            ],
        ),
        (
            "Charts",
            vec![
                ("gain", c.gain),
                ("loss", c.loss),
                ("chart_grid", c.chart_grid),
                ("chart1", c.chart1),
                ("chart2", c.chart2),
                ("chart3", c.chart3),
                ("chart4", c.chart4),
            ],
        ),
        (
            "Code",
            vec![
                ("syn_keyword", c.syn_keyword),
                ("syn_string", c.syn_string),
                ("syn_number", c.syn_number),
                ("syn_type", c.syn_type),
                ("syn_property", c.syn_property),
                ("syn_definition", c.syn_definition),
            ],
        ),
    ];
    let swatch = |(name, color): (&'static str, Hsla)| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .w(px(200.))
            .child(
                div()
                    .flex_none()
                    .size(tokens::MARK)
                    .rounded(tokens::R_ROW)
                    .border_1()
                    .border_color(c.border_strong)
                    .bg(color),
            )
            .child(div().text_size(tokens::TEXT_SMALL).child(name))
    };
    let low = contrast::check(&c).len();
    stack()
        .children(groups.map(|(name, colours)| {
            case(
                name,
                div()
                    .flex()
                    .flex_wrap()
                    .gap(tokens::SPACE_12)
                    .children(colours.into_iter().map(swatch)),
                cx,
            )
        }))
        .child(kit::meta(format!("{low} pairs are hard to read"), c.fg_muted))
        .into_any_element()
}

fn sizes(cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let texts = [
        ("TEXT_LARGE_TITLE", tokens::TEXT_LARGE_TITLE),
        ("TEXT_TITLE", tokens::TEXT_TITLE),
        ("TEXT_BODY", tokens::TEXT_BODY),
        ("TEXT_SMALL", tokens::TEXT_SMALL),
        ("TEXT_META", tokens::TEXT_META),
    ];
    let spaces = [
        ("SPACE_2", tokens::SPACE_2),
        ("SPACE_4", tokens::SPACE_4),
        ("SPACE_6", tokens::SPACE_6),
        ("SPACE_8", tokens::SPACE_8),
        ("SPACE_12", tokens::SPACE_12),
        ("SPACE_16", tokens::SPACE_16),
        ("SPACE_24", tokens::SPACE_24),
    ];
    let corners = [
        ("R_ROW", tokens::R_ROW),
        ("R_CONTROL", tokens::R_CONTROL),
        ("R_CARD", tokens::R_CARD),
    ];
    let row = |name: &'static str, sample: Div| {
        kit::still_row(name)
            .child(div().flex_1().child(sample))
            .child(kit::meta(name, c.fg_muted))
            .into_any_element()
    };
    let list = |rows: Vec<AnyElement>| kit::list(rows, kit::ROW_PAD, &c);
    let texts = texts.map(|(name, v)| row(name, div().text_size(v).text_color(c.fg_strong).child("Weekly review")));
    let spaces = spaces.map(|(name, v)| row(name, div().h(tokens::SPACE_8).w(v).bg(c.accent)));
    let corners = corners.map(|(name, v)| {
        let square = div().size(px(32.)).rounded(v).border_1().border_color(c.border_strong);
        row(name, square.bg(c.surf_panel))
    });
    let code = div()
        .font_family(tokens::FONT_CODE)
        .text_size(tokens::CODE)
        .child("let trip = 7;");
    stack()
        .child(case("Text", list(texts.into()), cx))
        .child(case("Code", code, cx))
        .child(case("Spaces", list(spaces.into()), cx))
        .child(case("Corners", list(corners.into()), cx))
        .into_any_element()
}
