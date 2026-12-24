use gpui_kit::*;
use tilework_gpui::chart;
use tilework_gpui::prelude::*;
use tilework_gpui::table::{self, Column, Row, Sort};

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    cx.new(|_| Trips {
        sort: Sort::down("price"),
    })
    .into()
})];

// docs: example
const COLUMNS: &[Column] = &[Column::first("Trip", "name"), Column::new("Price", "price", px(110.))];

struct Trips {
    sort: Sort,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let sort = self.sort;
        let mut trips = [("Oslo", 4200.), ("Bergen", 7950.), ("Trondheim", 3100.)];
        trips.sort_by(|a, b| match sort.by {
            "name" => sort.words(a.0, b.0),
            _ => sort.numbers(Some(a.1), Some(b.1)),
        });
        let pick = cx.listener(|trips, sort, _, cx| {
            trips.sort = *sort;
            cx.notify();
        });
        table::table("trips", COLUMNS, sort, pick, trips.len(), move |i, _, _| {
            let (name, price) = trips[i];
            Row {
                frame: kit::row(i, &c).aria_label(name),
                cells: vec![
                    kit::cut(name).into_any_element(),
                    table::number(chart::number_text(price), c.fg_strong, None, &c),
                ],
            }
        })
        .label("Trips")
    }
}
// docs: end
