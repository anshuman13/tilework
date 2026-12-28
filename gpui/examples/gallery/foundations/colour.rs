use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("layers", layers).bare(),
    Sample::still("words", words).bare(),
    Sample::still("status", status).bare(),
    Sample::still("surfaces", surfaces).bare(),
    Sample::still("text", text).bare(),
    Sample::still("states", states).bare(),
    Sample::still("lines", lines).bare(),
    Sample::still("hues", hues).bare(),
    Sample::still("charts", charts).bare(),
    Sample::still("heat", heat).bare(),
    Sample::still("code", code).bare(),
    Sample::still("terminal", terminal).bare(),
];

// Four large ones: what each is for, its name and its colour.
fn large(all: [(&'static str, &'static str, Hsla); 4], cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    let one = |(what, name, color)| {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .child(
                div()
                    .h(px(72.))
                    .mb(tokens::SPACE_8)
                    .rounded(tokens::R_CARD)
                    .border_1()
                    .border_color(c.border)
                    .bg(color),
            )
            .child(
                div()
                    .text_size(tokens::TEXT_SMALL)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(what),
            )
            .child(div().text_size(tokens::TEXT_META).text_color(c.fg_muted).child(name))
    };
    div()
        .flex()
        .gap(tokens::SPACE_16)
        .children(all.map(one))
        .into_any_element()
}

fn layers(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("Window", "surf_sidebar", c.surf_sidebar),
        ("Page", "surf_bg", c.surf_bg),
        ("Card", "surf_card", c.surf_card),
        ("Chosen", "list_selected", c.list_selected),
    ];
    large(all, cx)
}

fn words(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("Titles", "fg_strong", c.fg_strong),
        ("Text", "fg", c.fg),
        ("Descriptions", "fg_muted", c.fg_muted),
        ("Links", "accent", c.accent),
    ];
    large(all, cx)
}

fn status(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("Done", "ok", c.ok),
        ("Soon", "warn", c.warn),
        ("Failed", "err", c.err),
        ("Main action", "primary", c.primary),
    ];
    large(all, cx)
}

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
        (
            "background_quiet",
            c.background_quiet,
            "A quiet fill on the page, such as a message bubble",
        ),
        ("card", c.card, "The same: the track of a segmented control"),
        ("segment_on", c.segment_on, "The chosen part of that control"),
        ("field", c.field, "What is typed in"),
        ("card_hover", c.card_hover, "The heading of a table in a text"),
        ("list_hover", c.list_hover, "A row or a button under the pointer"),
        ("list_selected", c.list_selected, "The chosen row"),
        ("nav_selected", c.nav_selected, "The open row of a sidebar"),
        ("nav_hover", c.nav_hover, "Another row there under the pointer"),
        ("tab_selected", c.tab_selected, "The open tab of a bar"),
        (
            "list_focus_selected",
            c.list_focus_selected,
            "The row the arrow keys are on",
        ),
        ("background_lane", c.background_lane, "A column of a board"),
        ("background_lane_card", c.background_lane_card, "A card in that column"),
        ("scrim", c.scrim, "Over the window behind a dialog"),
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
        (
            "list_selected_text",
            c.list_selected_text,
            "The chosen row of a sidebar",
        ),
        (
            "on_primary",
            c.on_primary,
            "Text on the main button, and its focus ring",
        ),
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

fn heat(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("heat_loss3", c.heat_loss3),
        ("heat_loss2", c.heat_loss2),
        ("heat_loss1", c.heat_loss1),
        ("heat0", c.heat0),
        ("heat_gain1", c.heat_gain1),
        ("heat_gain2", c.heat_gain2),
        ("heat_gain3", c.heat_gain3),
        ("heat_text", c.heat_text),
    ];
    named(all, cx)
}

fn terminal(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("ansi0", c.ansi0),
        ("ansi1", c.ansi1),
        ("ansi2", c.ansi2),
        ("ansi3", c.ansi3),
        ("ansi4", c.ansi4),
        ("ansi5", c.ansi5),
        ("ansi6", c.ansi6),
        ("ansi7", c.ansi7),
        ("ansi8", c.ansi8),
        ("ansi9", c.ansi9),
        ("ansi10", c.ansi10),
        ("ansi11", c.ansi11),
        ("ansi12", c.ansi12),
        ("ansi13", c.ansi13),
        ("ansi14", c.ansi14),
        ("ansi15", c.ansi15),
    ];
    named(all, cx)
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    #[test]
    fn every_colour_is_on_the_page() {
        let tokens: serde_json::Value = serde_json::from_str(include_str!("../../../tokens/colours.json")).unwrap();
        let roles = tokens["roles"].as_object().unwrap().values();
        let names = roles.filter_map(|r| r["desktop"].as_array()).flatten();
        let page = include_str!("colour.rs");
        let missing: Vec<_> = names.filter(|n| !page.contains(&format!("({n}, c."))).collect();
        // A long one stands on lines of its own.
        let missing: Vec<_> = missing
            .into_iter()
            .filter(|n| !page.contains(&format!("            {n},\n            c.")))
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
