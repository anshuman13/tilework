use gpui_kit::component::slider::SliderState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(Player::new).into()).narrow(),
    Sample::still("range", range).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct Player {
    volume: Entity<SliderState>,
}

impl Player {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            volume: cx.new(|_| SliderState::new().min(0.).max(100.).step(5.).default_value(40.)),
        }
    }
}

impl Render for Player {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::slider("Volume", &self.volume)
    }
}
// docs: end

fn range(window: &mut Window, cx: &mut App) -> AnyElement {
    // docs: range
    let price = window.use_keyed_state("price", cx, |_, _| {
        SliderState::new()
            .min(0.)
            .max(3000.)
            .step(100.)
            .default_value(500.0..1800.0)
    });
    Field::slider("Price of a night", &price)
        // docs: end
        .into_any_element()
}

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let volume = window.use_keyed_state("volume", cx, |_, _| {
        SliderState::new().min(0.).max(100.).default_value(70.)
    });
    // docs: states
    Field::slider("Volume", &volume)
        .disabled(true)
        // docs: end
        .into_any_element()
}
