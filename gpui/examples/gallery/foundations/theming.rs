use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{NamedTheme, Palettes, contrast, themes};

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("themes", all).bare(), Sample::still("check", check)];

// Each theme as a small window: a list with a chosen row, a quiet bubble on the page and the main button.
fn all(_: &mut Window, cx: &mut App) -> AnyElement {
    let dark = Theme::of(cx).dark;
    let one = |theme: NamedTheme| {
        let both = theme.palettes();
        let c = if dark { both.dark } else { both.light };
        let row = |name: &'static str| {
            div()
                .px(tokens::SPACE_8)
                .py(tokens::SPACE_4)
                .rounded(tokens::R_ROW)
                .text_size(tokens::TEXT_META)
                .child(name)
        };
        let side = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(100.))
            .p(tokens::SPACE_8)
            .gap(tokens::SPACE_2)
            .border_r_1()
            .border_color(c.border)
            .rounded_l(tokens::R_CARD)
            .bg(c.surf_sidebar)
            .text_color(c.fg)
            .child(row(theme.name()).bg(c.list_selected).text_color(c.fg_strong))
            .child(row("Pointed").bg(c.list_hover))
            .child(row("Quiet").text_color(c.fg_muted));
        let bubble = div()
            .px(tokens::SPACE_12)
            .py(tokens::SPACE_8)
            .rounded(tokens::R_CARD)
            .bg(c.background_quiet)
            .text_size(tokens::TEXT_META)
            .text_color(c.fg)
            .child("See you at nine");
        let link = div()
            .text_size(tokens::TEXT_META)
            .text_color(c.accent)
            .child("Open the map");
        let page = div()
            .flex()
            .flex_col()
            .flex_1()
            .items_start()
            .p(tokens::SPACE_12)
            .gap(tokens::SPACE_8)
            .rounded_r(tokens::R_CARD)
            .bg(c.surf_bg)
            .child(bubble)
            .child(link)
            .child(kit::primary(theme.id(), "Send", "", &c));
        div()
            .flex()
            .w(px(288.))
            .rounded(tokens::R_CARD)
            .border_1()
            .border_color(c.border_strong)
            .child(side)
            .child(page)
    };
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_16)
        .children(themes::ALL.map(one))
        .into_any_element()
}

fn check(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: check
    // The accent for dark, then the one for light. This grey is too close to both pages.
    let grey = Palettes::accents(rgb(0x777777).into(), rgb(0x777777).into());
    let rows = contrast::check(&grey.light).into_iter().take(4).map(|low| {
        kit::still_row(SharedString::from(low.to_string()))
            .child(kit::icon("warning", tokens::ICON, c.warn))
            .child(div().flex_1().min_w_0().child(low.to_string()))
            .into_any_element()
    });
    kit::list(rows.collect(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, rgb};
    use tilework_gpui::{Palettes, Shape, Theme, contrast, themes, tokens};

    #[gpui_kit::test]
    fn the_colours_of_the_page_can_be_read(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(tilework_gpui::init);
        cx.update(|cx| {
            // docs: pick
            // What the settings of the app have.
            let id = "teal";
            themes::by_id(id).unwrap_or(themes::VIOLET).apply(cx);
            // docs: end
            // docs: accent
            // The accent for dark, then the one for light.
            let teal = Palettes::accents(rgb(0x00bfa6).into(), rgb(0x0b574b).into());
            Theme::set(teal, cx);
            // docs: end
            // docs: shape
            // After the colours, which set the default shape.
            let mut shape = Shape::default();
            shape.prop.height = tokens::HEIGHT_SMALL;
            shape.group_header.ground = |c| c.background_row_hover;
            Theme::set_shape(shape, cx);
            // docs: end
            assert_eq!(contrast::check(&teal.dark), []);
            assert_eq!(contrast::check(&teal.light), []);
        });
    }
}
