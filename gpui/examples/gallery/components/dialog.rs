use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trips::new(window, cx)).into())
        .after(&[Act::Click(30., 14.)], 400.)
        .centred(),
    Sample::view("answers", |_, cx| cx.new(|_| Leaving { asks: false }).into())
        .after(&[Act::Click(30., 14.)], 340.)
        .centred(),
];

// docs: example
struct Trips {
    name: Entity<InputState>,
    asks: bool,
}

impl Trips {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo")),
            asks: false,
        }
    }

    fn ask(&mut self, asks: bool, cx: &mut Context<Self>) {
        self.asks = asks;
        cx.notify();
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let new = Button::new("new", "New trip").on_click(cx.listener(|trips, _, _, cx| trips.ask(true, cx)));
        let dialog = self.asks.then(|| {
            let close = || cx.listener(|trips, _: &ClickEvent, _, cx| trips.ask(false, cx));
            Modal::new("new-trip", "New trip", close())
                .held()
                .focus(&self.name.focus_handle(cx))
                .child(Field::text("Name", &self.name))
                .button(Button::new("cancel", "Cancel").on_click(close()))
                .button(Button::new("make", "Make trip").primary().on_click(close()))
        });
        div().flex().child(new).children(dialog)
    }
}
// docs: end

// docs: answers
struct Leaving {
    asks: bool,
}

impl Render for Leaving {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let set = |asks: bool| {
            cx.listener(move |leaving, _: &ClickEvent, _, cx| {
                leaving.asks = asks;
                cx.notify();
            })
        };
        let dialog = self.asks.then(|| {
            Modal::new("leave", "Save the changes to Oslo?", set(false))
                .text("You moved the hotel and the museum to Saturday.")
                .button(Button::new("stay", "Cancel").on_click(set(false)))
                .button(Button::new("drop", "Don't save").on_click(set(false)))
                .button(Button::new("keep", "Save").primary().on_click(set(false)))
        });
        let close = Button::new("close", "Close the trip").on_click(set(true));
        div().flex().child(close).children(dialog)
    }
}
// docs: end
