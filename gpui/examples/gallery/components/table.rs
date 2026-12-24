use gpui_kit::*;
use tilework_gpui::chart;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;
use tilework_gpui::table::{self, Column, Row, Sort};

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| {
        cx.new(|_| Trips {
            sort: Sort::down("price"),
        })
        .into()
    }),
    Sample::still("foot", foot),
    Sample::still("menu", menu).after(&[Act::RightClick(200., 90.)], 230.),
];

// docs: example
const COLUMNS: &[Column] = &[
    Column::first("Trip", "name"),
    Column::new("Days", "days", px(70.)),
    Column::new("Price", "price", px(100.)),
    Column::new("A day", "each", px(100.)),
];

struct Trips {
    sort: Sort,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let sort = self.sort;
        let mut trips = [
            ("Oslo", 4., 4200.),
            ("Bergen", 5., 7950.),
            ("Trondheim", 2., 3100.),
            ("Tromsø", 6., 11_400.),
            ("Stavanger", 3., 3900.),
            ("Lofoten", 7., 9800.),
        ];
        trips.sort_by(|a, b| match sort.by {
            "name" => sort.words(a.0, b.0),
            "days" => sort.numbers(Some(a.1), Some(b.1)),
            "each" => sort.numbers(Some(a.2 / a.1), Some(b.2 / b.1)),
            _ => sort.numbers(Some(a.2), Some(b.2)),
        });
        let pick = cx.listener(|trips, sort, _, cx| {
            trips.sort = *sort;
            cx.notify();
        });
        table::table("trips", COLUMNS, sort, pick, trips.len(), move |i, _, _| {
            let (name, days, price) = trips[i];
            let number = |n: f64, color| table::number(chart::number_text(n), color, None, &c);
            Row {
                frame: kit::row(i, &c).aria_label(name),
                cells: vec![
                    kit::cut(name).into_any_element(),
                    number(days, c.fg),
                    number(price, c.fg_strong),
                    number((price / days).round(), c.fg_muted),
                ],
            }
        })
        .label("Trips")
    }
}
// docs: end

const BOOKED: &[Column] = &[
    Column::first("Booking", "name"),
    Column::new("Price", "price", px(100.)),
];

fn booking(i: usize, c: &Colors) -> Row<Stateful<Div>> {
    let (name, price) = [("Harbour House", "4,200"), ("Night train", "1,400"), ("Opera", "890")][i];
    Row {
        frame: kit::row(i, c).aria_label(name),
        cells: vec![
            kit::cut(name).into_any_element(),
            table::number(price, c.fg_strong, None, c),
        ],
    }
}

fn foot(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let (sort, pick) = (Sort::down("price"), |_: &Sort, _: &mut Window, _: &mut App| {
        println!("sort")
    });
    // docs: foot
    table::table("bookings", BOOKED, sort, pick, 3, move |i, _, _| booking(i, &c))
        .label("Bookings")
        .foot(Some(kit::show_all("all", 12, &c)))
        // docs: end
        .into_any_element()
}

fn menu(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let (sort, pick) = (Sort::down("price"), |_: &Sort, _: &mut Window, _: &mut App| {
        println!("sort")
    });
    // docs: menu
    table::table("paid", BOOKED, sort, pick, 3, move |i, _, _| booking(i, &c))
        .label("Bookings")
        .menu(|i| {
            let entries = vec![
                Entry::new("Open the ticket", "file", |_, _| println!("open")),
                Entry::new("Cancel the booking", "trash", |_, _| println!("ask first")).danger(),
            ];
            Some((format!("booking-{i}"), entries))
        })
        // docs: end
        .into_any_element()
}
