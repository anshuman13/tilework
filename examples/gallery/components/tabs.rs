use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trip { part: 0 }).into()),
    Sample::still("many", many),
];

// docs: example
struct Trip {
    part: usize,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let parts = [
            Choice::new("Plan"),
            Choice::new("Bookings").count(3),
            Choice::new("Costs"),
        ];
        let tabs =
            Choices::tabs("parts", "Parts of the trip", parts, self.part).on_pick(cx.listener(|trip, at, _, cx| {
                trip.part = *at;
                cx.notify();
            }));
        let body = ["Four days in Oslo", "Train, hotel, museum", "4,200 so far"][self.part];
        div().flex().flex_col().gap(tokens::SPACE_16).child(tabs).child(body)
    }
}
// docs: end

fn many(_: &mut Window, _: &mut App) -> AnyElement {
    let names = ["Overview", "Bookings", "Travellers", "Documents", "Costs", "Off"];
    let tabs = names.map(|name| Choice::new(name).disabled(name == "Off"));
    div()
        .w(px(360.))
        .child(Choices::tabs("many", "Parts", tabs, 3))
        .into_any_element()
}
