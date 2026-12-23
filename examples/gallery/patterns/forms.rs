use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::still("example", example).narrow()];

fn example(window: &mut Window, cx: &mut App) -> AnyElement {
    let mut state = |key: &'static str, value: &'static str| {
        window.use_keyed_state(key, cx, |window, cx| InputState::new(window, cx).default_value(value))
    };
    let name = state("name", "Weekend in Oslo");
    let budget = state("budget", "4,000 kr");
    // docs: example
    let buttons = div()
        .flex()
        .justify_end()
        .gap(tokens::SPACE_8)
        .child(Button::new("cancel", "Cancel"))
        .child(Button::new("save", "Save trip").primary());
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::text("Name", &name))
        .child(Field::text("Budget", &budget))
        .child(buttons)
        // docs: end
        .into_any_element()
}
