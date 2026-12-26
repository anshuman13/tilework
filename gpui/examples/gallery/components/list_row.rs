use gpui_kit::*;
use tilework_gpui::keys;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("still", still),
    Sample::still("dragged", dragged),
    Sample::still("focused", focused).after(&[Act::Key("tab"), Act::Key("down")], 0.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let trips = [("Oslo", "Four days", "22 Dec"), ("Bergen", "Two days", "14 Jan")];
    let rows = trips.map(|(name, about, day)| {
        kit::row(name, &c)
            .aria_label(name)
            .child(kit::lines(name, Some(about.into()), &c))
            .child(kit::end(day, c.fg_muted))
            .on_click(move |_, _, _| println!("open {name}"))
            .into_any_element()
    });
    kit::list(rows.into(), kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn still(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: still
    let row = kit::still_row("kim")
        .child(kit::lines("Kim Berg", None, &c))
        .child(Button::new("invite", "Invite").on_click(|_, _, _| println!("invite")));
    // docs: end
    kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c).into_any_element()
}

fn focused(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: focused
    let rows = ["Oslo", "Bergen"].map(|name| {
        let row = kit::row(name, &c)
            .aria_label(name)
            .child(kit::lines(name, None, &c))
            .on_click(move |_, _, _| println!("open {name}"));
        kit::stop(row, &c, cx).into_any_element()
    });
    keys::over(div().id("trips"), "Trips", None)
        .child(kit::list(rows.into(), kit::ROW_PAD, &c))
        // docs: end
        .into_any_element()
}

fn dragged(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: dragged
    let rows = ["Oslo", "Bergen"].map(|name| {
        kit::row(name, &c)
            .child(kit::lines(name, None, &c))
            .on_drag(name, |name, _, _, cx| cx.new(|_| kit::Dragged::new(*name)))
            .into_any_element()
    });
    let list = kit::list(rows.into(), kit::ROW_PAD, &c);
    // docs: end
    let card = cx.new(|_| kit::Dragged::new("Oslo"));
    div()
        .relative()
        .child(list)
        .child(div().absolute().top(px(30.)).left(px(150.)).child(card))
        .into_any_element()
}
