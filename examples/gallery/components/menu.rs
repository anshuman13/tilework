use gpui_kit::*;
use std::rc::Rc;
use tilework_gpui::prelude::*;

use tilework_gpui::menu::{self, Entry};

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example).after(&[Act::Click(576., 14.)], 180.),
    Sample::still("row", row).after(&[Act::RightClick(200., 22.)], 150.),
    Sample::still("choose", choose)
        .after(&[Act::Click(30., 14.)], 150.)
        .centred(),
    Sample::still("filter", filter).after(&[Act::Click(576., 14.)], 220.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let actions = vec![
        Entry::new("Rename", "edit", |_, _| println!("rename")).keys("f2"),
        Entry::new("Copy link", "copy", |_, _| println!("copy")).keys("secondary-shift-c"),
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
        .child(menu::button("oslo", actions.clone()).of("Oslo"));
    let row = menu::on_right_click("oslo", kit::round_ends(row, true, true), actions);
    kit::list(vec![row], kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn choose(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: choose
    let orders = ["Newest", "Oldest"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
    menu::select("order", "Newest", Rc::new(orders.into()))
        // docs: end
        .into_any_element()
}

fn filter(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: filter
    let filters = vec![
        Entry::toggle("Only mine", true, |_, _| println!("changed")).group("Show"),
        Entry::toggle("With a hotel", false, |_, _| println!("changed")),
        Entry::toggle("Newest first", true, |_, _| println!("changed")).group("Order"),
    ];
    kit::title_bar("Trips", None, &c)
        .child(menu::filter("filter", filters))
        // docs: end
        .into_any_element()
}
