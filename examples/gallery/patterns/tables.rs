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
        Column::new("Price", "price", px(80.)),
        Column::new("State", "state", px(80.)),
    ];
    let bookings = [
        ("Harbour House", "4,200.00", "Paid", Tone::Ok),
        ("Old Mill", "11,850.50", "Not paid", Tone::Warn),
        ("Cabin by the lake", "-", "Asked for", Tone::Neutral),
    ];
    table::table(
        "bookings",
        COLUMNS,
        Sort::up("name"),
        |_, _, _| println!("sort"),
        bookings.len(),
        move |i, _, _| {
            let (name, price, state, tone) = bookings[i];
            Row {
                frame: kit::row(i, &c).aria_label(name),
                cells: vec![
                    kit::cut(name).into_any_element(),
                    table::number(price, c.fg_strong, None, &c),
                    Tag::new(i, state).tone(tone).into_any_element(),
                ],
            }
        },
    )
    .label("Bookings")
    // docs: end
    .into_any_element()
}
