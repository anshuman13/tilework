use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::table::{self, Column, Row, Sort};

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example)];

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    // Each column is as wide as its longest value or its heading.
    const COLUMNS: &[Column] = &[
        Column::first("Booking", "name"),
        Column::new("State", "state", px(110.)),
        Column::new("Price", "price", px(110.)),
    ];
    let bookings = [
        ("Harbour House", "Paid", Tone::Ok, "4,200.00"),
        ("Old Mill", "Not paid", Tone::Warn, "11,850.50"),
        ("Cabin by the lake", "Asked for", Tone::Neutral, "-"),
    ];
    table::table(
        "bookings",
        COLUMNS,
        Sort::up("name"),
        |_, _, _| println!("sort"),
        bookings.len(),
        move |i, _, _| {
            let (name, state, tone, price) = bookings[i];
            Row {
                frame: kit::row(i, &c).aria_label(name),
                cells: vec![
                    kit::cut(name).into_any_element(),
                    Tag::new(i, state).tone(tone).into_any_element(),
                    table::number(price, c.fg_strong, None, &c),
                ],
            }
        },
    )
    .label("Bookings")
    // docs: end
    .into_any_element()
}
