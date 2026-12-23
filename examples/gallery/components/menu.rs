use gpui_kit::*;
use std::rc::Rc;
use tilework_gpui::prelude::*;

use gpui_kit::component::button::Button as Plain;
use gpui_kit::component::menu::DropdownMenu;
use tilework_gpui::menu::{self, Entry};

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).after(&[Act::Click(576., 14.)], 180.),
    Sample::still("row", row).after(&[Act::RightClick(200., 22.)], 150.),
    Sample::still("choose", choose),
    Sample::still("filter", filter).after(&[Act::Click(576., 14.)], 130.),
    Sample::still("parts", parts).after(&[Act::Click(576., 14.)], 180.),
    Sample::still("keys", keys).after(&[Act::Click(30., 14.)], 130.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let actions = vec![
        Entry::new("Rename", "edit", |_, _| println!("rename")),
        Entry::new("Copy link", "copy", |_, _| println!("copy")),
        Entry::new("Delete", "trash", |_, _| println!("ask first")).danger(),
    ];
    kit::title_bar("Oslo", None, &c)
        .child(menu::more("more", actions))
        // docs: end
        .into_any_element()
}

fn row(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: row
    let actions = Rc::new(vec![
        Entry::new("Rename", "edit", |_, _| println!("rename")),
        Entry::new("Delete", "trash", |_, _| println!("ask first")).danger(),
    ]);
    let row = kit::row("oslo", &c)
        .child(kit::lines("Oslo", Some("Four days in May".into()), &c))
        .child(menu::button("oslo", actions.clone()));
    let row = menu::on_right_click("oslo", kit::round_ends(row, true, true), actions);
    kit::list(vec![row], kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn choose(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: choose
    let orders = ["Newest", "Oldest"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
    let people = ["Kim", "Alex", "Robin"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_16)
        .child(menu::select("order", "Newest", Rc::new(orders.into())))
        .child(menu::count(
            "people",
            "3 people".into(),
            "Who comes along".into(),
            people.into(),
            c.fg_muted,
        ))
        // docs: end
        .into_any_element()
}

fn filter(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: filter
    let filters = vec![
        Entry::toggle("Only mine", true, |_, _| println!("changed")),
        Entry::toggle("With a hotel", false, |_, _| println!("changed")),
    ];
    kit::title_bar("Trips", None, &c)
        .child(menu::filter("filter", filters))
        // docs: end
        .into_any_element()
}

fn parts(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: parts
    let by_date = false;
    let view = vec![
        Entry::toggle("By name", !by_date, |_, _| println!("name")),
        Entry::toggle("By date", by_date, |_, _| println!("date")),
        Entry::toggle("Show past trips", false, |_, _| println!("past")).apart(),
    ];
    kit::title_bar("Trips", None, &c)
        .child(menu::filter_on("view", by_date, view))
        // docs: end
        .into_any_element()
}

fn keys(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: keys
    let trip = Plain::new("trip").label("Trip").dropdown_menu(|menu, _, _| {
        menu.item(kit::menu_item("Open", "↩", false))
            .item(kit::menu_item("Delete", "⌫", true))
    });
    // docs: end
    div().flex().child(trip).into_any_element()
}
