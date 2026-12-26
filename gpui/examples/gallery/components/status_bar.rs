use gpui_kit::*;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;
use tilework_gpui::{status_bar, status_item};

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("menu", menu).after(&[Act::Click(573., 148.)], 160.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let bar = status_bar(&c)
        .child(status_item("saved", "Saved 14:02", "check", &c))
        .child(div().flex_1())
        .child(status_item("zoom", "100%", "", &c).on_click(|_, _, _| println!("zoom")));
    // docs: end
    let days = ["Friday", "Saturday"].map(|day| kit::row(day, &c).child(kit::lines(day, None, &c)).into_any_element());
    div()
        .border_1()
        .border_color(c.border)
        .child(
            div()
                .p(tokens::SPACE_16)
                .child(kit::list(days.into(), kit::ROW_PAD, &c)),
        )
        .child(bar)
        .into_any_element()
}

fn menu(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: menu
    let places = vec![
        Entry::new("Laptop", "vm", |_, _| println!("laptop"))
            .note("Now")
            .on(true),
        Entry::new("Phone", "device-mobile", |_, _| println!("phone")).note("14:02"),
    ];
    let bar = status_bar(&c)
        .child(status_item("saved", "Saved 14:02", "check", &c))
        .child(div().flex_1())
        .child(status_item("places", "Synced with", "vm", &c).icon_only().menu(places));
    // docs: end
    div().pt(px(136.)).child(bar).into_any_element()
}
