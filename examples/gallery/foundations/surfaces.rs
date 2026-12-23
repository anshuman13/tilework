use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("layers", layers), Sample::still("corners", corners)];

fn layers(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: layers
    let over = div()
        .absolute()
        .right(tokens::SPACE_12)
        .bottom(tokens::SPACE_12)
        .p(tokens::SPACE_16)
        .rounded(tokens::R_DIALOG)
        .border_1()
        .border_color(c.border)
        .bg(c.surf_overlay)
        .shadow_lg()
        .child("3. Over the page, with a shadow");
    let card = kit::card(&c)
        .p(tokens::SPACE_16)
        .pb(px(88.))
        .child("2. A card on the page, with a line");
    let page = div().flex_1().p(tokens::SPACE_24).bg(c.surf_bg).child(card);
    let side = div()
        .w(px(150.))
        .p(tokens::SPACE_16)
        .border_r_1()
        .border_color(c.border)
        .bg(c.surf_sidebar)
        .child("1. The window around the page");
    div()
        .relative()
        .flex()
        .border_1()
        .border_color(c.border)
        .child(side)
        .child(page)
        .child(over)
        // docs: end
        .into_any_element()
}

fn corners(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let all = [
        ("R_ROW", tokens::R_ROW, "A row, and marks inside one"),
        ("R_CONTROL", tokens::R_CONTROL, "A button or a field"),
        ("R_MENU", tokens::R_MENU, "A menu"),
        ("R_CARD", tokens::R_CARD, "A card or a list"),
        ("R_DIALOG", tokens::R_DIALOG, "A dialog"),
    ];
    let rows = all.map(|(name, size, what)| {
        let square = div()
            .flex_none()
            .size(tokens::SPACE_40)
            .rounded(size)
            .border_1()
            .border_color(c.control)
            .bg(c.surf_panel);
        kit::still_row(name)
            .child(square)
            .child(kit::lines(name, Some(what.into()), &c))
            .child(kit::meta(format!("{} px", f32::from(size)), c.fg_muted))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c).into_any_element()
}
