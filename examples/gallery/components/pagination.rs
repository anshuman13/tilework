use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Archive { page: 5 }).into()),
    Sample::still("states", states),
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
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(tokens::SPACE_12)
        .child(Pagination::new("first", 0, 20))
        .child(Pagination::new("few", 1, 3))
        .child(Pagination::new("off", 1, 3).disabled(true))
        .into_any_element()
}
