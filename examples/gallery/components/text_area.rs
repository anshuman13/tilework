use gpui_kit::component::input::TextareaState;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Note::new(window, cx)).into()).narrow(),
    Sample::still("states", states).narrow(),
];

// docs: example
struct Note {
    text: Entity<TextareaState>,
}

impl Note {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Three rows at first, and up to eight as the text grows.
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder("What to remember")
        });
        Self { text }
    }
}

impl Render for Note {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::area("Notes", &self.text)
    }
}
// docs: end

fn states(window: &mut Window, cx: &mut App) -> AnyElement {
    let long = window.use_keyed_state("long", cx, |window, cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .default_value("The train leaves from platform 4.")
    });
    let fixed = window.use_keyed_state("fixed", cx, |window, cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .default_value("Written by the hotel")
    });
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Field::area("Message", &long).error(Some("Leave out the platform, it can change")))
        .child(Field::area("House rules", &fixed).disabled(true))
        // docs: end
        .into_any_element()
}
