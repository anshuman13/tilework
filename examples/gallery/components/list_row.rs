use gpui_kit::*;
use tilework_gpui::keys;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("long", long),
    Sample::still("focused", example).after(&[Act::Key("tab"), Act::Key("down")], 0.),
];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let trips = [
        ("Oslo", "Four days, by train", "22 Dec"),
        ("Bergen", "Two days, by plane", "14 Jan"),
    ];
    let rows = trips.map(|(name, about, day)| {
        let row = kit::row(name, &c)
            .aria_label(name)
            .child(kit::tile("calendar", c.hue_blue))
            .child(kit::lines(name, Some(about.into()), &c))
            .child(kit::end(day, c.fg_muted))
            .on_click(move |_, _, _| println!("open {name}"));
        // The arrow keys stop at it.
        kit::stop(row, &c, cx).into_any_element()
    });
    let list = kit::list(rows.into(), kit::TILE_INSET, &c);
    keys::over(div().id("trips"), "Trips", None)
        .child(list)
        // docs: end
        .into_any_element()
}

fn long(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = vec![
        kit::row("long", &c)
            .child(kit::lines(
                "A title that is longer than its row has room for is cut, and a tooltip shows all of it",
                Some("The muted line is cut too, but it has no tooltip, so nothing you need stands only there".into()),
                &c,
            ))
            .child(kit::meta("3 nights", c.fg_muted))
            .into_any_element(),
        kit::still_row("still")
            .child(kit::lines("A row that opens nothing", None, &c))
            .child(kit::button("invite", "Invite", &c))
            .into_any_element(),
    ];
    kit::list(rows, kit::ROW_PAD, &c).into_any_element()
}
