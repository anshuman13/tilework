use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Stay::new(window, cx)).into()).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct Stay {
    nights: Entity<InputState>,
}

impl Stay {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let nights = cx.new(|cx| InputState::new(window, cx).default_value("3").min(1.).max(30.).step(1.));
        Self { nights }
    }
}

impl Render for Stay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::number("Nights", &self.nights)
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let weight = window.use_keyed_state("weight", cx, |window, cx| {
        InputState::new(window, cx).default_value("31")
    });
    let fixed = window.use_keyed_state("fixed", cx, |window, cx| InputState::new(window, cx).default_value("2"));
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(
            Field::number("Luggage", &weight)
                .suffix("kg")
                .error(Some("At most 23 kg")),
        )
        .child(Field::number("Travellers", &fixed).disabled(true))
        // docs: end
        .into_any_element()
}
