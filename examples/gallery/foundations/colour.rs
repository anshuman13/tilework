use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("surfaces", surfaces),
    Sample::still("text", text),
    Sample::still("states", states),
    Sample::still("lines", lines),
    Sample::still("hues", hues),
    Sample::still("charts", charts),
    Sample::still("code", code),
];

fn swatch(color: Hsla, cx: &App) -> Div {
    div()
        .flex_none()
        .size(tokens::H_CONTROL)
        .rounded(tokens::R_CONTROL)
        .border_1()
        .border_color(Theme::of(cx).c.border_strong)
        .bg(color)
}

// Each colour with its name and what it is for.
fn told<const N: usize>(rows: [(&'static str, Hsla, &'static str); N], cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = rows.map(|(name, color, what)| {
        kit::still_row(name)
            .child(swatch(color, cx))
            .child(kit::lines(name, Some(what.into()), &c))
            .into_any_element()
    });
    kit::list(rows.into(), kit::TILE_INSET, &c).into_any_element()
}

// Colours that are told apart, not ranked.
fn named<const N: usize>(all: [(&'static str, Hsla); N], cx: &App) -> AnyElement {
    let one = |(name, color)| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .w(px(180.))
            .child(swatch(color, cx))
            .child(div().text_size(tokens::TEXT_SMALL).child(name))
    };
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_12)
        .children(all.map(one))
        .into_any_element()
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    // docs: example
    let c = Theme::of(cx).c;
    div()
        .p(tokens::SPACE_16)
        .rounded(tokens::R_CARD)
        .border_1()
        .border_color(c.border_card)
        .bg(c.surf_card)
        .child(div().text_color(c.fg_strong).child("Bergen"))
        .child(div().text_color(c.fg_muted).child("3 nights in May"))
        .child(div().text_color(c.warn).child("Pay before Friday"))
        // docs: end
        .into_any_element()
}

fn surfaces(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = [
        ("surf_bg", c.surf_bg, "The page"),
        ("surf_sidebar", c.surf_sidebar, "The list at the side of the window"),
        ("surf_chrome", c.surf_chrome, "The bars of the window"),
        (
            "surf_panel",
            c.surf_panel,
            "A panel beside the page, and blocks of code",
        ),
        ("surf_card", c.surf_card, "A card or list on the page"),
        ("surf_overlay", c.surf_overlay, "A dialog, menu or toast"),
        ("card", c.card, "The track of a segmented control"),
        ("segment_on", c.segment_on, "The chosen part of that control"),
        ("field", c.field, "What is typed in"),
        ("card_hover", c.card_hover, "A row of a card under the pointer"),
        ("list_hover", c.list_hover, "A row of the side list under the pointer"),
        ("list_selected", c.list_selected, "The chosen row"),
        (
            "list_focus_selected",
            c.list_focus_selected,
            "The row the arrow keys are on",
        ),
        ("accent_soft", c.accent_soft, "Where a dragged file will land"),
    ];
    told(rows, cx)
}

fn text(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = [
        ("fg_strong", c.fg_strong, "Titles and what is chosen"),
        ("fg", c.fg, "Text"),
        (
            "fg_muted",
            c.fg_muted,
            "What can be skipped: descriptions, times, icons",
        ),
        ("accent", c.accent, "Links and where the user is"),
        ("on_primary", c.on_primary, "Text on the main button"),
        ("on_err_fill", c.on_err_fill, "Text on the button that deletes"),
    ];
    told(rows, cx)
}

fn states(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = [
        ("primary", c.primary, "The main button, and switches that are on"),
        ("accent_2", c.accent_2, "The line under the chosen tab"),
        ("ok", c.ok, "Done, or as it should be"),
        ("warn", c.warn, "Look at it soon"),
        ("modified", c.modified, "Changed and not saved"),
        ("err", c.err, "Failed, late or deleting"),
        ("err_fill", c.err_fill, "The button that deletes"),
    ];
    told(rows, cx)
}

fn lines(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = [
        ("border", c.border, "Between rows, and between the parts of a window"),
        ("border_card", c.border_card, "Around a card"),
        ("border_strong", c.border_strong, "Around a field or a button"),
        ("control", c.control, "The ring of a check, and a switch that is off"),
        ("focus", c.focus, "The ring around what has the keyboard"),
        ("selection", c.selection, "Behind text that is selected"),
        ("scroll_thumb", c.scroll_thumb, "The handle of a scroll bar"),
        ("knob", c.knob, "The knob of a switch"),
    ];
    told(rows, cx)
}

fn hues(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("hue_blue", c.hue_blue),
        ("hue_sky", c.hue_sky),
        ("hue_teal", c.hue_teal),
        ("hue_green", c.hue_green),
        ("hue_amber", c.hue_amber),
        ("hue_orange", c.hue_orange),
        ("hue_magenta", c.hue_magenta),
        ("hue_violet", c.hue_violet),
    ];
    named(all, cx)
}

fn charts(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("chart1", c.chart1),
        ("chart2", c.chart2),
        ("chart3", c.chart3),
        ("chart4", c.chart4),
        ("chart5", c.chart5),
        ("chart6", c.chart6),
        ("gain", c.gain),
        ("loss", c.loss),
        ("chart_grid", c.chart_grid),
    ];
    named(all, cx)
}

fn code(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("syn_keyword", c.syn_keyword),
        ("syn_string", c.syn_string),
        ("syn_number", c.syn_number),
        ("syn_type", c.syn_type),
        ("syn_property", c.syn_property),
        ("syn_definition", c.syn_definition),
    ];
    named(all, cx)
}
