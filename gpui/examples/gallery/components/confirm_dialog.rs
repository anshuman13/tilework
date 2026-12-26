use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trip { asks: false }).into())
        .after(&[Act::Click(30., 14.)], 280.)
        .centred(),
    Sample::view("safe", |_, cx| cx.new(|_| Move { asks: false }).into())
        .after(&[Act::Click(30., 14.)], 240.)
        .centred(),
    Sample::view("for-good", |_, cx| cx.new(|_| Empty { asks: false }).into())
        .after(&[Act::Click(30., 14.)], 340.)
        .centred(),
];

// docs: example
struct Trip {
    asks: bool,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ask = |asks: bool| {
            cx.listener(move |trip, _: &ClickEvent, _, cx| {
                trip.asks = asks;
                cx.notify();
            })
        };
        let question = self.asks.then(|| {
            let text = "Its 12 days and 3 bookings go with it. This cannot be undone.";
            kit::dialog(
                "delete-trip",
                "Delete the trip?",
                text,
                "Delete",
                ask(false),
                ask(false),
            )
            .deletes()
        });
        div()
            .flex()
            .child(Button::new("delete", "Delete trip").on_click(ask(true)))
            .children(question)
    }
}
// docs: end

struct Move {
    asks: bool,
}

impl Render for Move {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ask = |asks: bool| {
            cx.listener(move |trip, _: &ClickEvent, _, cx| {
                trip.asks = asks;
                cx.notify();
            })
        };
        let question = self.asks.then(|| {
            // docs: safe
            let text = "Everyone on the trip gets a message.";
            kit::dialog("move", "Move the trip to May?", text, "Move", ask(false), ask(false))
            // docs: end
        });
        div()
            .flex()
            .child(Button::new("move-trip", "Move trip").on_click(ask(true)))
            .children(question)
    }
}

struct Empty {
    asks: bool,
}

impl Render for Empty {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ask = |asks: bool| {
            cx.listener(move |trip, _: &ClickEvent, _, cx| {
                trip.asks = asks;
                cx.notify();
            })
        };
        let question = self.asks.then(|| {
            // docs: for-good
            let text = "Nothing brings these files back.";
            kit::dialog("empty", "Delete 3 files?", text, "Delete", ask(false), ask(false))
                .files(["tickets.pdf", "map.png", "notes.md"])
                .note("The trip itself stays.")
                .for_good()
            // docs: end
        });
        div()
            .flex()
            .child(Button::new("empty-trip", "Delete files").on_click(ask(true)))
            .children(question)
    }
}
