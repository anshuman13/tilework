use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trips::new(window, cx)).into())
        .after(&[Act::Click(30., 14.)], 320.),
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
                .text("You can change all of it later.")
                .focus(&self.name.focus_handle(cx))
                .child(Field::text("Name", &self.name))
                .button(Button::new("cancel", "Cancel").on_click(close()))
                .button(Button::new("make", "Make trip").primary().on_click(close()))
        });
        div().flex().child(new).children(dialog)
    }
}
// docs: end
