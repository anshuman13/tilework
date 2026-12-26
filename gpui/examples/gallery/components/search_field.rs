use gpui_kit::component::input::InputState;
use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{menu, menu::Entry};

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trips::new(window, cx)).into()).narrow(),
    Sample::still("with-filter", with_filter).narrow(),
    Sample::still("small", small).narrow(),
];

// docs: example
struct Trips {
    words: Entity<InputState>,
}

impl Trips {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            words: cx.new(|cx| InputState::new(window, cx).placeholder("Search trips")),
        }
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        kit::search(&self.words, &Theme::of(cx).c)
    }
}
// docs: end

fn with_filter(window: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let words = window.use_keyed_state("words", cx, |window, cx| {
        InputState::new(window, cx).default_value("Oslo")
    });
    // docs: with-filter
    let filters = vec![
        Entry::toggle("Only mine", true, |_, _| println!("changed")),
        Entry::toggle("With a hotel", false, |_, _| println!("changed")),
    ];
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(kit::search(&words, &c))
        .child(menu::filter("filter", filters))
        // docs: end
        .into_any_element()
}

fn small(window: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let words = window.use_keyed_state("words", cx, |window, cx| {
        InputState::new(window, cx).placeholder("Search trips")
    });
    // docs: small
    let years = vec![
        Entry::toggle("This year", true, |_, _| println!("this")),
        Entry::toggle("Every year", false, |_, _| println!("every")),
    ];
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_8)
        .child(kit::search_small(&words, &c))
        .child(menu::choose("years", years).tall())
        // docs: end
        .into_any_element()
}
