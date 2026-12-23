use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::view("example", |window, cx| {
    cx.new(|cx| NewTrip::new(window, cx)).into()
})];

// docs: example
struct NewTrip {
    name: Entity<InputState>,
    budget: Entity<InputState>,
    notes: Entity<TextareaState>,
    shared: bool,
}

impl NewTrip {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo")),
            budget: cx.new(|cx| InputState::new(window, cx)),
            notes: cx.new(|cx| TextareaState::new(window, cx).rows(3)),
            shared: false,
        }
    }
}

impl Render for NewTrip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        // Fields of one part stand closer together than the parts.
        let part = |title: &'static str| {
            let head = kit::heading(title, None, &c);
            move |fields: Vec<AnyElement>| {
                let fields = div().flex().flex_col().gap(tokens::SPACE_16).children(fields);
                kit::group(head, fields)
            }
        };
        let share = cx.listener(|trip, on, _, cx| {
            trip.shared = *on;
            cx.notify();
        });
        let trip = part("Trip")(vec![
            Field::text("Name", &self.name)
                .help("Shown in the list of trips")
                .into_any_element(),
            Field::area("Notes (optional)", &self.notes).into_any_element(),
        ]);
        let money = part("Money")(vec![
            Field::text("Budget", &self.budget)
                .suffix("kr")
                .help("For the whole trip, without the train")
                .into_any_element(),
            Checkbox::new("shared", "Split the costs", self.shared)
                .help("Everyone on the trip sees what was paid")
                .on_change(share)
                .into_any_element(),
        ]);
        let buttons = div()
            .flex()
            .justify_end()
            .gap(tokens::SPACE_8)
            .child(Button::new("cancel", "Cancel"))
            .child(Button::new("save", "Save trip").primary());
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_24)
            .child(trip)
            .child(money)
            .child(buttons)
    }
}
// docs: end
