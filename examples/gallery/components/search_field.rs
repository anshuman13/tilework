use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::{menu, menu::Entry};

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |window, cx| cx.new(|cx| Trips::new(window, cx)).into()),
    Sample::still("with-filter", with_filter),
];

// docs: example
struct Trips {
    words: Entity<InputState>,
}

impl Trips {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Search trips"));
        cx.subscribe(&words, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { words }
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = self.words.read(cx).value().to_lowercase();
        let found: Vec<_> = ["Oslo", "Bergen", "Trondheim"]
            .into_iter()
            .filter(|name| name.to_lowercase().contains(&words))
            .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element())
            .collect();
        let list = if found.is_empty() {
            kit::empty("No trip has that name", &c)
        } else {
            kit::list(found, kit::ROW_PAD, &c)
        };
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(kit::search(&self.words, &c))
            .child(list)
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
