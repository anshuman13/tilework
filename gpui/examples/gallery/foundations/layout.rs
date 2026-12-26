use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{status_bar, status_item, window_bar};

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("window", window),
    Sample::still("together", together).centred(),
    Sample::still("spaces", spaces).bare(),
    Sample::still("heights", heights).bare(),
];

fn window(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: window
    let side = Sidebar::new("pages", "Pages").narrow(true).group(
        "",
        [
            SideItem::new("trips", "Trips").icon("calendar").on(true),
            SideItem::new("bills", "Bills").icon("credit-card").count(3),
        ],
    );
    let rows = ["Bergen", "Oslo"].map(|name| {
        kit::row(name, &c)
            .child(kit::lines(name, Some("3 nights".into()), &c))
            .into_any_element()
    });
    let head = kit::title_bar("Trips", None, &c).child(Button::new("new", "New trip").primary());
    let body = kit::body().child(kit::group(
        kit::section("May", &c),
        kit::list(rows.into(), kit::ROW_PAD, &c),
    ));
    let page = kit::held(head, kit::page("page", body));
    let window = div()
        .flex()
        .flex_col()
        .size_full()
        .child(window_bar("Trips", &c).child(IconButton::new("find", "Search", "search")))
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(side)
                .child(div().flex_1().min_w_0().child(page)),
        )
        .child(status_bar(&c).child(status_item("saved", "Saved 14:02", "check", &c)));
    // docs: end
    div()
        .h(px(320.))
        .border_1()
        .border_color(c.border)
        .bg(c.surf_bg)
        .overflow_hidden()
        .child(window)
        .into_any_element()
}

// A bar of a size, beside its name and what it is for.
fn told(bar: Div, name: &'static str, size: Pixels, what: &'static str, cx: &App) -> AnyElement {
    let c = Theme::of(cx).c;
    kit::still_row(name)
        .child(div().flex_none().w(px(64.)).child(bar.bg(c.accent)))
        .child(kit::lines(name, Some(what.into()), &c))
        .child(kit::meta(format!("{} px", f32::from(size)), c.fg_muted))
        .into_any_element()
}

fn spaces(_: &mut Window, cx: &mut App) -> AnyElement {
    let all = [
        ("SPACE_2", tokens::SPACE_2, "Between two parts of one mark"),
        ("SPACE_4", tokens::SPACE_4, "Between an icon and its count"),
        ("SPACE_6", tokens::SPACE_6, "Between an icon and its label"),
        ("SPACE_8", tokens::SPACE_8, "Between controls, and inside a row"),
        ("SPACE_12", tokens::SPACE_12, "Inside a card or menu"),
        ("SPACE_16", tokens::SPACE_16, "Around the content of a panel"),
        ("SPACE_24", tokens::SPACE_24, "Between sections"),
        (
            "SPACE_32",
            tokens::SPACE_32,
            "Between the parts of a page, and at its sides",
        ),
        ("SPACE_40", tokens::SPACE_40, "Before a heading in text that is read"),
        ("SPACE_48", tokens::SPACE_48, "Under the last part of a page"),
    ];
    let rows = all.map(|(name, size, what)| told(div().h(tokens::SPACE_8).w(size), name, size, what, cx));
    kit::list(rows.into(), kit::ROW_PAD, &Theme::of(cx).c).into_any_element()
}

fn together(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: together
    let part = |label, field: &'static str| {
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_4) // a label belongs to its value
            .child(div().text_color(c.fg_muted).child(label))
            .child(field)
    };
    let section = |title, parts: [Div; 2]| {
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12) // the values of one section
            .child(kit::section(title, &c))
            .children(parts)
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_32) // between the sections
        .child(section(
            "There",
            [part("Train", "08:25 from Oslo"), part("Seat", "42, at the window")],
        ))
        .child(section(
            "Back",
            [part("Train", "15:59 from Bergen"), part("Seat", "17, at the aisle")],
        ))
        // docs: end
        .into_any_element()
}

fn heights(_: &mut Window, cx: &mut App) -> AnyElement {
    let all = [
        ("H_PILL", tokens::H_PILL, "A tag or a count"),
        ("H_TREE", tokens::H_TREE, "A row in a tree"),
        ("H_CONTROL", tokens::H_CONTROL, "A button or a field"),
        ("H_NAV", tokens::H_NAV, "A row in the side list"),
        ("H_LIST", tokens::H_LIST, "A row in a dense list, or its search"),
        ("H_HEADER", tokens::H_HEADER, "The header of a panel"),
        ("ROW_H", tokens::ROW_H, "A row in a table"),
        ("H_BAR", tokens::H_BAR, "The bar over a page"),
        ("H_ROW_TWO", tokens::H_ROW_TWO, "A row with two lines"),
        (
            "kit::ROW_MIN",
            kit::ROW_MIN,
            "A row in a list, which grows with its text",
        ),
    ];
    let rows = all.map(|(name, size, what)| told(div().h(size).w(tokens::SPACE_8), name, size, what, cx));
    kit::list(rows.into(), kit::ROW_PAD, &Theme::of(cx).c).into_any_element()
}
