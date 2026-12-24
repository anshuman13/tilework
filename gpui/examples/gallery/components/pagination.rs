use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Archive { page: 5 }).into()).centred(),
    Sample::still("states", states).centred(),
];

// docs: example
struct Archive {
    page: usize,
}

impl Render for Archive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Pagination::new("pages", self.page, 20).on_pick(cx.listener(|archive, page, _, cx| {
            archive.page = *page;
            cx.notify();
        }))
    }
}
// docs: end

fn states(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: states
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(Pagination::new("first", 0, 5))
        .child(Pagination::new("loading", 1, 5).disabled(true))
        // docs: end
        .into_any_element()
}
