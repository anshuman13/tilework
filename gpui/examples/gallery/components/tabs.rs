use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trip { part: 0 }).into()),
    Sample::still("count", count),
    Sample::still("many", many).narrow(),
    Sample::still("pills", pills),
    Sample::still("states", states),
];

// docs: example
struct Trip {
    part: usize,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let parts = ["Plan", "Bookings", "Costs"].map(Choice::new);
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

fn count(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: count
    let parts = [Choice::new("Plan"), Choice::new("Bookings").count(3)];
    Choices::tabs("count", "Parts of the trip", parts, 0)
        // docs: end
        .into_any_element()
}

fn many(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: many
    let parts = ["Overview", "Bookings", "Travellers", "Documents", "Costs"].map(Choice::new);
    Choices::tabs("many", "Parts of the trip", parts, 0)
        // docs: end
        .into_any_element()
}

fn pills(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: pills
    let parts = [Choice::new("Open").count(4), Choice::new("Done"), Choice::new("All")];
    Choices::pills("pills", "Bookings", parts, 0)
        // docs: end
        .into_any_element()
}

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    let parts = [Choice::new("Plan"), Choice::new("Costs").disabled(true)];
    Choices::tabs("states", "Parts of the trip", parts, 0)
        // docs: end
        .into_any_element()
}
